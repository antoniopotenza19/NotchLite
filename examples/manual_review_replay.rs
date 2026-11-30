// Original NotchLite headless test harness. SPDX-License-Identifier: Apache-2.0
// Uses the real session/STT/AI modules; its only audio type is a PCM data struct.
#![allow(dead_code)]
#[path="../src/call_stt.rs"] mod call_stt;
#[path="../src/call_session.rs"] mod call_session;
#[path="../src/call_ai.rs"] mod call_ai;
#[path="../src/call_coach.rs"] mod call_coach;
#[path="../src/codex_bridge.rs"] mod codex_bridge;
#[path="../src/codex_server.rs"] mod codex_server;
mod call_audio {
    #[derive(Debug)]
    pub struct AudioChunk {pub generation:u64,pub pcm:Vec<i16>,pub sample_rate:u32}
}
use std::{fs::OpenOptions,io::Read,path::Path,thread,time::{Duration,Instant}};
use std::os::windows::fs::{MetadataExt,OpenOptionsExt};
use serde_json::json;
fn read_fixture(path:&Path)->Result<(Vec<i16>,String),String>{
    call_coach::validate_local_path(path)?;
    let file=OpenOptions::new().read(true).custom_flags(0x00200000).open(path).map_err(|e|e.to_string())?;
    let meta=file.metadata().map_err(|e|e.to_string())?;
    if !meta.is_file()||meta.file_attributes()&0x400!=0{return Err("Use regular local WAV files, without reparse points".into());}
    let limit=call_stt::MAX_SAMPLES*2+65536;
    let mut bytes=Vec::new();file.take((limit+1) as u64).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>limit{return Err("Fixture exceeds the bounded eight-second WAV limit".into());}
    let hash=ring::digest::digest(&ring::digest::SHA256,&bytes).as_ref().iter().map(|byte|format!("{byte:02x}")).collect();
    Ok((call_stt::read_wav(&bytes)?,hash))
}
fn feed(session:&mut call_session::CallSession,pcm:&[i16])->Result<(),String>{
    for frame in pcm.chunks(1600){
        session.push_audio(call_audio::AudioChunk{generation:1,pcm:frame.to_vec(),sample_rate:16000})?;
        session.tick()?;
    }Ok(())
}
fn await_question(session:&mut call_session::CallSession)->Result<call_session::ReviewSnapshot,String>{
    let until=Instant::now()+Duration::from_secs(50);
    loop{
        session.tick()?;
        if let Some(snapshot)=session.take_review()?{return Ok(snapshot);}
        if Instant::now()>=until{return Err("File-only ASR barrier timed out".into());}
        thread::sleep(Duration::from_millis(20));
    }
}
fn answer(session:&mut call_session::CallSession,snapshot:&call_session::ReviewSnapshot,sequence:u64,enabled:bool)->Result<serde_json::Value,String>{
    if !enabled{return Ok(json!({"providerInvoked":false}));}
    let began=Instant::now();
    let mut worker=call_ai::Worker::start_task(1,snapshot.context.clone(),call_ai::TextTask::for_review_language(&snapshot.language))?;
    worker.submit(sequence,&snapshot.text)?;
    loop{
        // Later audio continues through the actual ASR queue while this request runs.
        session.tick()?;
        let state=worker.snapshot();
        if let Some(error)=state.last_error{return Err(error);}
        if let Some((id,text))=state.suggestion{
            if id!=sequence{return Err("Wrong finite request sequence".into());}
            let model=state.model;let requests=state.requests;worker.stop();
            return Ok(json!({"providerInvoked":true,"model":model,"requests":requests,"elapsedMillis":began.elapsed().as_millis(),"text":text,"resultsScrubbed":worker.snapshot().suggestion.is_none()}));
        }
        if began.elapsed()>Duration::from_secs(90){return Err("Finite review timed out".into());}
        thread::sleep(Duration::from_millis(20));
    }
}
fn main()->Result<(),String>{
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len())||args.len()==3&&args[2]!="--with-ai"{
        return Err("Use manual_review_replay <absolute first WAV> <absolute second WAV> [--with-ai]. File-only; --with-ai sends recognized text to the configured subscription service.".into());
    }
    let with_ai=args.len()==3;
    let(first,first_hash)=read_fixture(Path::new(&args[0]))?;
    let(second,second_hash)=read_fixture(Path::new(&args[1]))?;
    let mut config=call_stt::Configuration::discover()?;config.language="en".into();
    let profile=config.profile_label();
    let mut session=call_session::CallSession::new(1,config,"Synthetic C++ technical questions in English; no personal history or real call.".into(),true)?;
    feed(&mut session,&first)?;
    let first_boundary=session.begin_review()?; // Simulated explicit key, not a Windows key injection.
    feed(&mut session,&second)?; // Spoken input after the key is retained for the next request.
    let one=await_question(&mut session)?;
    if one.boundary!=first_boundary||one.generation!=1{return Err("First boundary mismatch".into());}
    let first_answer=answer(&mut session,&one,1,with_ai)?;
    if !session.ack_review(one.boundary){return Err("First acknowledgement rejected".into());}
    let second_boundary=session.begin_review()?;
    if second_boundary<=first_boundary{return Err("Later question did not receive a newer boundary".into());}
    let two=await_question(&mut session)?;
    if two.boundary!=second_boundary{return Err("Second boundary mismatch".into());}
    let second_answer=answer(&mut session,&two,2,with_ai)?;
    if !session.ack_review(two.boundary){return Err("Second acknowledgement rejected".into());}
    let retained=session.transcript.clone();session.stop();
    println!("{}",json!({"firstFixtureSha256":first_hash,"secondFixtureSha256":second_hash,"profile":profile,
        "first":{"boundary":one.boundary,"recognizedText":one.text,"reply":first_answer},
        "second":{"boundary":two.boundary,"recognizedText":two.text,"reply":second_answer},
        "retainedTranscript":retained,"actualSessionAndStt":true,"simulatedKey":true,"osHotkeyExercised":false,
        "windowsCaptureExercised":false,"microphoneOpened":false,"audioPlayback":false,"guiOpened":false,"generatedCodeExecuted":false}));
    Ok(())
}

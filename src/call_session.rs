// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! One explicitly confirmed call. Audio and pending text are memory bounded.
use crate::call_audio::AudioChunk;
use crate::call_stt::{Configuration, SttWorker, SubmitOutcome};
use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

const RATE: usize = 16_000;
const FRAME: usize = 1_600;
const LIMIT: usize = 6 * RATE;
const SILENCE: usize = RATE * 6 / 10;

/// Submit-to-polled-result time includes queueing, inference and polling delay.
/// Keep metadata bounded even when results or queued segments are replaced.
#[derive(Default)]
struct SegmentLatency { submitted: BTreeMap<u64, Instant>, last: Option<Duration>, replaced: u64 }
impl SegmentLatency {
    fn submit(&mut self, id: u64, now: Instant, replaced: bool) {
        self.submitted.insert(id, now);
        while self.submitted.len() > 32 { self.submitted.pop_first(); }
        if replaced { self.replaced = self.replaced.saturating_add(1); }
    }
    fn complete(&mut self, id: u64, now: Instant) {
        self.last = self.submitted.remove(&id).and_then(|sent| now.checked_duration_since(sent));
        self.submitted.retain(|pending, _| *pending > id);
    }
}

fn above_noise_floor(frame:&[i16])->bool {
    frame.iter().map(|v|i64::from(*v).pow(2)as u64).sum::<u64>()>180*180*frame.len()as u64
}

/// Prepare only the owned transcription PCM, after capture health was measured.
/// Bounded gain helps quiet output reach the existing RMS gate and ASR; it is
/// not a voice detector. Keep silence and strong input unchanged, and leave the
/// downstream speech detector responsible for rejecting non-speech audio.
fn prepare_quiet_pcm(pcm:&mut [i16]) {
    let peak=pcm.iter().map(|sample|i32::from(*sample).abs()).max().unwrap_or(0);
    if peak==0||peak>=6_000{return;}
    let gain=(6_000/peak).min(32);
    if gain<=1{return;}
    for sample in pcm {
        *sample=i32::from(*sample).saturating_mul(gain).clamp(i16::MIN as i32,i16::MAX as i32) as i16;
    }
}

#[derive(Default)]
struct Segmenter { samples: Vec<i16>, lead: Vec<i16>, quiet: usize, voiced: usize, continuation: bool,
    received_samples: u64, voiced_samples: u64 }
struct Segment { samples: Vec<i16>, overlaps_previous: bool }
impl Segmenter {
    fn has_new_voice(&self)->bool {self.voiced>0}
    /// Close only fresh speech at the explicit key boundary. Retained overlap
    /// is context, never fresh speech; a second seal cannot resend it alone.
    fn seal(&mut self)->Option<Segment>{
        if !self.has_new_voice(){return None;}
        let mut samples=std::mem::take(&mut self.samples);
        let overlaps_previous=self.continuation;
        self.samples.extend_from_slice(&samples[samples.len().saturating_sub(RATE/2)..]);
        self.continuation=self.samples.chunks(FRAME).any(above_noise_floor);
        self.voiced=0;self.quiet=0;self.lead.clear();
        samples.resize(samples.len().max(RATE),0);
        Some(Segment{samples,overlaps_previous})
    }
    fn push(&mut self, input: &[i16]) -> Vec<Segment> {
        let mut output = Vec::new();
        for frame in input.chunks(FRAME) {
            let speech = above_noise_floor(frame);
            self.received_samples=self.received_samples.saturating_add(frame.len() as u64);
            if speech {self.voiced_samples=self.voiced_samples.saturating_add(frame.len() as u64);}
            if self.samples.is_empty() && !speech {
                self.lead.extend_from_slice(frame);
                let trim = self.lead.len().saturating_sub(RATE / 5);
                self.lead.drain(..trim);
                continue;
            }
            if self.samples.is_empty() { self.samples.append(&mut self.lead); }
            self.samples.extend_from_slice(frame);
            if speech { self.voiced += frame.len(); self.quiet = 0; } else { self.quiet += frame.len(); }
            let full = self.samples.len() >= LIMIT;
            if full || self.quiet >= SILENCE {
                let mut samples = std::mem::take(&mut self.samples);
                let continuation = self.continuation;
                self.continuation = false;
                if self.voiced >= RATE / 10 {
                    // Forced cuts overlap by 0.5s; text merging removes repeated words.
                    if full && self.quiet < SILENCE {
                        self.samples.extend_from_slice(&samples[samples.len().saturating_sub(RATE / 2)..]);
                        // A silent retained tail shares timing, but no spoken
                        // words. Do not let it erase a genuine repeated reply.
                        self.continuation = self.samples.chunks(FRAME).any(above_noise_floor);
                    }
                    // Preserve short acknowledgements such as "sì" after a pause.
                    samples.resize(samples.len().max(RATE), 0);
                    output.push(Segment { samples, overlaps_previous: continuation });
                }
                // Retained overlap has already been transcribed. It must not
                // count as new speech, especially if a forced cut ended in
                // silence; otherwise the following pause sends an overlap-only
                // or entirely silent segment back to Whisper.
                self.voiced = 0;
                self.quiet = 0;
            }
        }
        output
    }
}

fn tail(text: &str, bytes: usize) -> String {
    let mut start = text.len().saturating_sub(bytes);
    while !text.is_char_boundary(start) { start += 1; }
    text[start..].to_string()
}
/// Add only the new suffix when consecutive audio segments overlap.
/// A forced audio cut can change the final sentence punctuation, but must not
/// turn two repeated words into new speech. Only plain words qualify for that
/// comparison; numbers, C++ identifiers/operators and ellipses stay literal.
fn boundary_word(word:&str)->&str {
    let stem=word.strip_suffix(&['.',',','?','!',';',':'][..]).unwrap_or(word);
    if stem.chars().next().is_some_and(char::is_alphabetic)
        &&stem.chars().next_back().is_some_and(char::is_alphabetic)
        &&stem.chars().all(|c|c.is_alphabetic()||matches!(c,'\''|'\u{2019}')) {stem}else{word}
}
fn merge(previous: &mut String, text: &str, overlaps: bool) -> String {
    let next: Vec<_> = text.split_whitespace().collect();
    let old: Vec<_> = previous.split_whitespace().rev().take(20).collect::<Vec<_>>().into_iter().rev().collect();
    let overlap = if overlaps { (1..=old.len().min(next.len())).rev().find(|&n| {
        let prior=&old[old.len()-n..];let head=&next[..n];
        prior.iter().zip(head).all(|(a,b)|a.to_lowercase()==b.to_lowercase())
            // Only the new punctuation rule requires case-sensitive anchors
            // throughout. The original exact-token casefold rule stays intact.
            ||(n>=2&&prior[..n-1]==head[..n-1]
                &&boundary_word(prior[n-1])==boundary_word(head[n-1]))
    }).unwrap_or(0) } else { 0 };
    let suffix = next[overlap..].join(" ");
    if !suffix.is_empty() {
        if !previous.is_empty() { previous.push('\n'); }
        previous.push_str(&suffix);
        *previous = tail(previous, 16_384);
    }
    suffix
}

/// The reader rolls over at the accepted key boundary, while the original
/// transcript remains available for overlap removal and the sealed AI request.
/// Late ASR results for that boundary must never reappear in the next question.
#[derive(Default)]
struct ReaderTranscript { after: u64, text: String }
impl ReaderTranscript {
    fn append(&mut self, id:u64, fresh:&str) {
        if id<=self.after || fresh.is_empty(){return;}
        if !self.text.is_empty(){self.text.push('\n');}
        self.text.push_str(fresh);self.text=tail(&self.text,16_384);
    }
    fn clear_through(&mut self,boundary:u64) {
        // A retry owns the original boundary; keep the speech accumulated since.
        if boundary>self.after{self.after=boundary;self.text.clear();}
    }
}

const MAX_DEFERRED:usize=4;
const MAX_REVIEW_BYTES:usize=16_384;
const MAX_REVIEW_UNITS:usize=256;
const REVIEW_WAIT:Duration=Duration::from_secs(45);

struct PendingSegment {id:u64,segment:Segment}
#[derive(Default)]
struct SegmentQueue {pending:VecDeque<PendingSegment>,inflight:Option<u64>}
impl SegmentQueue {
    fn has_room(&self)->bool{self.pending.len()<MAX_DEFERRED}
    fn push(&mut self,id:u64,segment:Segment)->Result<(),String>{
        if !self.has_room(){return Err("Trascrizione troppo in ritardo: coda piena, ascolto da arrestare senza scartare segmenti.".into());}
        self.pending.push_back(PendingSegment{id,segment});Ok(())
    }
    fn ready(&mut self)->Option<PendingSegment>{
        if self.inflight.is_some(){return None;}
        let segment=self.pending.pop_front()?;self.inflight=Some(segment.id);Some(segment)
    }
    fn complete(&mut self,id:u64)->Result<(),String>{
        if self.inflight!=Some(id){return Err("Esito di trascrizione fuori ordine: richiesta AI non inviata.".into());}
        self.inflight=None;Ok(())
    }
    fn busy(&self)->bool{self.inflight.is_some()||!self.pending.is_empty()}
}

struct TextUnit {id:u64,text:String}
#[derive(Clone,Copy,PartialEq,Eq)]
enum ReviewPhase{Waiting,InFlight,Failed}
struct ReviewRequest {boundary:u64,phase:ReviewPhase,started:Instant,context:String,language:String,cached:Option<String>}
#[derive(Default)]
struct ReviewStore {units:VecDeque<TextUnit>,bytes:usize,overflow_from:Option<u64>,request:Option<ReviewRequest>}
impl ReviewStore {
    fn append(&mut self,id:u64,text:String)->bool{
        if text.trim().is_empty(){return true;}
        if self.overflow_from.is_some(){return false;}
        let size=text.len()+usize::from(!self.units.is_empty());
        if self.bytes.saturating_add(size)>MAX_REVIEW_BYTES||self.units.len()>=MAX_REVIEW_UNITS{
            self.overflow_from=Some(id);return false;
        }
        self.bytes+=size;self.units.push_back(TextUnit{id,text});true
    }
    fn gap_at(&self,boundary:u64)->bool{self.overflow_from.is_some_and(|first|first<=boundary)}
    fn begin(&mut self,boundary:u64,completed:u64,context:&str,language:&str,now:Instant)->Result<u64,String>{
        if let Some(request)=&mut self.request{
            if request.phase!=ReviewPhase::Failed{return Err("Una richiesta AI è già in preparazione o elaborazione.".into());}
            request.phase=ReviewPhase::Waiting;request.started=now;return Ok(request.boundary);
        }
        if self.gap_at(boundary){return Err("La domanda accumulata supera 16 KiB o 256 frasi: premi Stop e conferma una nuova sessione; nessun testo incompleto è stato inviato.".into());}
        if boundary<=completed&&!self.units.iter().any(|unit|unit.id<=boundary){return Err("Nessuna nuova frase riconosciuta da inviare all'AI.".into());}
        self.request=Some(ReviewRequest{boundary,phase:ReviewPhase::Waiting,started:now,context:context.into(),language:language.into(),cached:None});Ok(boundary)
    }
    fn take(&mut self,completed:u64,now:Instant)->Result<Option<(u64,String,String,String)>,String>{
        let Some(request)=self.request.as_ref() else{return Ok(None)};
        if request.phase!=ReviewPhase::Waiting{return Ok(None);}
        let boundary=request.boundary;
        if now.saturating_duration_since(request.started)>=REVIEW_WAIT{
            self.request.as_mut().unwrap().phase=ReviewPhase::Failed;
            return Err("La trascrizione della domanda non è pronta entro 45 s. Puoi riprovare la stessa richiesta; l'ascolto continua.".into());
        }
        if completed<boundary{return Ok(None);}
        if self.gap_at(boundary){
            self.request.as_mut().unwrap().phase=ReviewPhase::Failed;
            return Err("Trascrizione incompleta: limite del buffer raggiunto. Nessuna richiesta AI inviata; premi Stop e conferma una nuova sessione.".into());
        }
        let text=if let Some(cached)=&request.cached{cached.clone()}else{self.units.iter().filter(|unit|unit.id<=boundary).map(|unit|unit.text.as_str()).collect::<Vec<_>>().join("\n")};
        if text.trim().is_empty(){self.request=None;return Err("Il trascrittore non ha riconosciuto parole nella domanda; nessuna richiesta AI inviata.".into());}
        let request=self.request.as_mut().unwrap();request.cached=Some(text.clone());request.phase=ReviewPhase::InFlight;
        Ok(Some((boundary,text,request.context.clone(),request.language.clone())))
    }
    fn ack(&mut self,boundary:u64)->bool{
        if !self.request.as_ref().is_some_and(|request|request.boundary==boundary&&request.phase==ReviewPhase::InFlight){return false;}
        self.units.retain(|unit|unit.id>boundary);
        self.bytes=self.units.iter().map(|unit|unit.text.len()).sum::<usize>()+self.units.len().saturating_sub(1);
        self.request=None;true
    }
    fn fail(&mut self,boundary:u64)->bool{
        if let Some(request)=&mut self.request{if request.boundary==boundary{request.phase=ReviewPhase::Failed;return true;}}false
    }
    fn busy(&self)->bool{self.request.as_ref().is_some_and(|request|request.phase!=ReviewPhase::Failed)}
    fn retryable(&self)->bool{self.request.as_ref().is_some_and(|request|request.phase==ReviewPhase::Failed&&!self.gap_at(request.boundary))}
    fn allows_request(&self)->bool{self.retryable()||self.request.is_none()&&self.overflow_from.is_none()}
}

#[derive(Clone,Debug)]
pub struct ReviewSnapshot {pub generation:u64,pub boundary:u64,pub text:String,pub context:String,pub language:String}

pub struct CallSession {
    pub generation: u64,
    stt: SttWorker,
    segmenter: Segmenter,
    pub transcript: String,
    reader: ReaderTranscript,
    pub notice: Option<String>,
    pub suggestion: String,
    pub context: String,
    with_ai: bool,
    language: String,
    stopped: bool,
    profile_label: String,
    next_segment: u64,
    last_result: u64,
    completed_results: u64,
    empty_results: u64,
    overlaps: BTreeMap<u64, bool>,
    latency: SegmentLatency,
    queue: SegmentQueue,
    review: ReviewStore,
}
impl CallSession {
    /// Controller lifecycle tests only; owns no audio, files, thread or runtime.
    #[cfg(test)]
    pub(crate) fn ai_fixture(generation:u64)->Self {
        Self {generation,stt:SttWorker::inert_fixture(),segmenter:Segmenter::default(),transcript:String::new(),reader:ReaderTranscript::default(),notice:None,suggestion:String::new(),context:String::new(),
            with_ai:true,language:"en".into(),stopped:false,profile_label:String::new(),next_segment:0,last_result:0,completed_results:0,empty_results:0,
            overlaps:BTreeMap::new(),latency:SegmentLatency::default(),queue:SegmentQueue::default(),review:ReviewStore::default()}
    }
    pub fn new(generation: u64, config: Configuration, context: String, with_ai: bool) -> Result<Self, String> {
        if context.len() > 2048 { return Err("Obiettivo della call troppo lungo".into()); }
        let notice=if config.vad_model.is_none(){Some("Riconoscimento senza rilevatore vocale: aggiorna il profilo con Setup-CallTranscription.ps1 per ridurre il testo spurio nelle pause.".into())}else{None};
        let profile_label=config.profile_label();let language=config.language.clone();
        let stt=SttWorker::new(config)?;
        // Explicit AI mode grants a later key request. It starts no Coach,
        // account request or transcript submission while words accumulate.
        Ok(Self { generation,stt,segmenter:Segmenter::default(),transcript:String::new(),reader:ReaderTranscript::default(),notice,suggestion:String::new(),context,
            with_ai,language,stopped:false,profile_label,next_segment:0,last_result:0,completed_results:0,empty_results:0,
            overlaps:BTreeMap::new(),latency:SegmentLatency::default(),queue:SegmentQueue::default(),review:ReviewStore::default() })
    }
    fn enqueue(&mut self,segment:Segment)->Result<(),String>{
        if !self.queue.has_room(){return Err("Trascrizione troppo in ritardo: coda piena, nessun segmento viene sostituito.".into());}
        let id=self.next_segment.checked_add(1).ok_or("Limite dei segmenti audio raggiunto")?;
        self.overlaps.insert(id,segment.overlaps_previous);
        self.queue.push(id,segment)?;self.next_segment=id;self.latency.submit(id,Instant::now(),false);Ok(())
    }
    fn submit_next(&mut self)->Result<(),String>{
        if let Some(pending)=self.queue.ready(){
            if self.stt.submit_segment(self.generation,pending.id,pending.segment.samples)?!=SubmitOutcome::Queued{
                return Err("Ordine dei segmenti non garantito: nessuna domanda parziale viene inviata.".into());
            }
        }Ok(())
    }
    pub fn push_audio(&mut self,mut chunk:AudioChunk)->Result<(),String>{
        if self.stopped{return Err("Sessione call arrestata".into());}
        if chunk.generation!=self.generation{return Ok(());}
        if chunk.sample_rate!=RATE as u32||chunk.pcm.len()>RATE{return Err("Formato o dimensione audio inattesi".into());}
        prepare_quiet_pcm(&mut chunk.pcm);
        for segment in self.segmenter.push(&chunk.pcm){self.enqueue(segment)?;}
        self.submit_next()
    }
    pub fn tick(&mut self)->Result<(),String>{
        if self.stopped{return Ok(());}
        if let Some(result)=self.stt.poll(){
            if result.generation!=self.generation{return Ok(());}
            if result.dropped_results>0{return Err("Un esito di trascrizione è stato perso: richiesta AI annullata.".into());}
            self.queue.complete(result.segment_id)?;
            let text=result.text?;
            self.latency.complete(result.segment_id,Instant::now());
            self.completed_results=self.completed_results.saturating_add(1);
            if text.trim().is_empty(){self.empty_results=self.empty_results.saturating_add(1);}
            let overlap=self.last_result.checked_add(1)==Some(result.segment_id)&&self.overlaps.get(&result.segment_id).copied().unwrap_or(false);
            let fresh=merge(&mut self.transcript,&text,overlap);
            self.reader.append(result.segment_id,&fresh);
            self.last_result=result.segment_id;self.overlaps.retain(|id,_|*id>result.segment_id);
            if self.with_ai&&!self.review.append(result.segment_id,fresh){
                self.notice=Some("Buffer domanda pieno (16 KiB o 256 frasi): la trascrizione continua, ma premi Stop e conferma una nuova sessione per inviare altre domande complete.".into());
            }
        }
        self.submit_next()
    }
    pub fn begin_review(&mut self)->Result<u64,String>{
        if self.stopped||!self.with_ai{return Err("Avvia Trascrivi + AI prima di richiedere una risposta.".into());}
        if self.review.request.is_some(){return self.review.begin(self.next_segment,self.last_result,&self.context,&self.language,Instant::now());}
        if self.review.overflow_from.is_some(){return Err("Buffer domanda completo oltre il limite: premi Stop e conferma una nuova sessione; nessun testo parziale viene inviato.".into());}
        if self.segmenter.has_new_voice(){
            if !self.queue.has_room(){return Err("Trascrittore occupato: attendi gli esiti prima di inviare la domanda.".into());}
            if let Some(segment)=self.segmenter.seal(){self.enqueue(segment)?;}
        }
        let boundary=self.review.begin(self.next_segment,self.last_result,&self.context,&self.language,Instant::now())?;
        self.submit_next()?;
        self.reader.clear_through(boundary);Ok(boundary)
    }
    pub fn visible_transcript(&self)->&str{&self.reader.text}
    pub fn take_review(&mut self)->Result<Option<ReviewSnapshot>,String>{
        if self.stopped{return Ok(None);}
        Ok(self.review.take(self.last_result,Instant::now())?.map(|(boundary,text,context,language)|ReviewSnapshot{generation:self.generation,boundary,text,context,language}))
    }
    pub fn ack_review(&mut self,boundary:u64)->bool{!self.stopped&&self.review.ack(boundary)}
    pub fn fail_review(&mut self,boundary:u64)->bool{!self.stopped&&self.review.fail(boundary)}
    pub fn review_busy(&self)->bool{!self.stopped&&self.review.busy()}
    /// Permission to handle the explicit key, not a prediction that words are
    /// ready. Audio may still be in AudioMonitor and is drained before begin_review.
    /// begin_review remains authoritative and rejects an empty snapshot without AI.
    pub fn can_review(&self)->bool{!self.stopped&&self.with_ai&&self.review.allows_request()}
    pub fn ai_enabled(&self)->bool{self.with_ai}
    pub fn profile_label(&self)->&str{&self.profile_label}
    pub fn recognition_language(&self)->&str{&self.language}
    pub fn ai_status(&self)->Option<String>{self.with_ai.then(||self.ai_feedback().unwrap())}
    pub fn ai_feedback(&self)->Option<String>{
        self.with_ai.then(||{
            if self.review.overflow_from.is_some_and(|first|self.review.request.as_ref().is_none_or(|request|first<=request.boundary)){
                return "Buffer domanda incompleto: premi Stop e conferma una nuova sessione; nessun testo parziale viene inviato.".into();
            }
            match self.review.request.as_ref().map(|request|request.phase){
                Some(ReviewPhase::Waiting)=>"Completo la trascrizione fino al tasto; l'ascolto continua…",
                Some(ReviewPhase::InFlight)=>"Domanda inviata: l'ascolto continua per la prossima richiesta.",
                Some(ReviewPhase::Failed)=>"Richiesta non completata: premi Rispondi per riprovare la stessa domanda.",
                None=>"Trascrivo senza invio automatico. Premi Rispondi o Ctrl+Caps Lock.",
            }.into()
        })
    }
    pub fn progress_label(&self)->String{
        let elapsed=self.latency.last.map(|elapsed|format!("{:.1}s",elapsed.as_secs_f64())).unwrap_or_else(||"—".into());
        format!("Audio {:.1}s · sopra soglia {:.1}s · segmenti {} · esiti {} (vuoti {}) · ultimo invio→esito {} · coda {}/{}",
            self.segmenter.received_samples as f64/RATE as f64,self.segmenter.voiced_samples as f64/RATE as f64,
            self.next_segment,self.completed_results,self.empty_results,elapsed,self.queue.pending.len(),MAX_DEFERRED)
    }
    pub fn reader_feedback(&self)->Option<&'static str>{
        if self.next_segment>self.last_result{Some("Trascrizione in elaborazione…")}
        else if self.segmenter.received_samples>=12*RATE as u64&&self.segmenter.voiced_samples==0{Some("Audio ricevuto, ma sotto la soglia vocale. Se l'altra persona sta parlando, controlla sorgente e volume in Controlli.")}
        else if self.reader.after>0&&self.reader.text.is_empty(){Some("In ascolto per la prossima domanda…")}
        else if self.completed_results>0&&self.transcript.is_empty(){Some("Audio elaborato, nessuna parola riconosciuta. Controlla sorgente e lingua in Controlli.")}else{None}
    }
    pub fn stop(&mut self){
        self.stopped=true;self.stt.stop();self.segmenter=Segmenter::default();self.overlaps.clear();self.latency=SegmentLatency::default();
        self.queue=SegmentQueue::default();self.review=ReviewStore::default();
    }
}
impl Drop for CallSession{fn drop(&mut self){self.stop();}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quiet_voice_reaches_segmentation_without_changing_the_capture_buffer() {
        let raw:Vec<i16>=(0..RATE).map(|index|((index as f64*std::f64::consts::TAU*200.0/RATE as f64).sin()*40.0).round() as i16).collect();
        assert_eq!(raw.iter().map(|sample|sample.abs()).max(),Some(40));
        assert!(raw.chunks(FRAME).all(|frame|!above_noise_floor(frame)));
        let mut prepared=raw.clone();let buffer=prepared.as_ptr();
        prepare_quiet_pcm(&mut prepared);
        assert_eq!(prepared.as_ptr(),buffer,"Preparation reuses the owned chunk allocation");
        assert!(raw.iter().all(|sample|sample.abs()<=40));
        assert!(prepared.chunks(FRAME).all(above_noise_floor));
        let mut segmenter=Segmenter::default();
        assert!(segmenter.push(&prepared).is_empty());
        let output=segmenter.push(&[0;SILENCE]);
        assert_eq!(output.len(),1);
        assert_eq!(&output[0].samples[..RATE],prepared.as_slice());
        assert_eq!(segmenter.voiced_samples,RATE as u64);
        assert!(segmenter.seal().is_none(),"A finished quiet phrase is not fresh review audio");
    }
    #[test]
    fn quiet_gain_leaves_digital_silence_and_one_bit_noise_below_the_gate() {
        for mut pcm in [vec![0;RATE],(0..RATE).map(|index|if index%2==0{1}else{-1}).collect()] {
            prepare_quiet_pcm(&mut pcm);
            assert!(pcm.iter().all(|sample|sample.abs()<=32));
            assert!(pcm.chunks(FRAME).all(|frame|!above_noise_floor(frame)));
            let mut segmenter=Segmenter::default();
            for _ in 0..12{assert!(segmenter.push(&pcm).is_empty());}
            assert_eq!(segmenter.voiced_samples,0);
            assert!(segmenter.seal().is_none());
        }
    }
    #[test]
    fn a_single_quiet_impulse_is_not_promoted_to_a_voice_segment() {
        let mut pcm=vec![0;RATE];pcm[RATE/2]=40;
        prepare_quiet_pcm(&mut pcm);
        assert_eq!(pcm[RATE/2],1_280);
        assert!(pcm.chunks(FRAME).all(|frame|!above_noise_floor(frame)));
        let mut segmenter=Segmenter::default();
        assert!(segmenter.push(&pcm).is_empty());
        assert!(segmenter.push(&[0;SILENCE]).is_empty());
        assert!(segmenter.seal().is_none());
    }
    #[test]
    fn quiet_gain_is_bounded_never_attenuates_and_handles_pcm_extremes() {
        let mut empty=[];prepare_quiet_pcm(&mut empty);
        for peak in 1..=6_000i32 {
            let mut pcm=[-(peak as i16),0,peak as i16];prepare_quiet_pcm(&mut pcm);
            let amplified=i32::from(pcm[2]);
            assert!((peak..=peak*32).contains(&amplified));
            assert!(amplified<=6_000);assert_eq!(i32::from(pcm[0]),-amplified);assert_eq!(pcm[1],0);
        }
        for mut pcm in [[i16::MIN,0,i16::MAX],[-6_000,20,6_000],[-20,6_001,0]] {
            let original=pcm;prepare_quiet_pcm(&mut pcm);assert_eq!(pcm,original);
        }
    }
    #[test]
    fn prepared_quiet_voice_preserves_manual_review_seals_and_overlap() {
        let mut voice=vec![40;FRAME*3];prepare_quiet_pcm(&mut voice);
        let mut segmenter=Segmenter::default();segmenter.push(&voice);
        let first=segmenter.seal().unwrap();assert!(!first.overlaps_previous);
        assert!(segmenter.seal().is_none());
        segmenter.push(&voice);assert!(segmenter.seal().unwrap().overlaps_previous);
        assert!(segmenter.seal().is_none());
    }
    #[test]
    fn latency_metadata_is_bounded_and_only_measures_a_matching_result() {
        let now = Instant::now();
        let mut latency = SegmentLatency::default();
        for id in 1..=100 { latency.submit(id, now, id > 1); }
        assert_eq!(latency.submitted.len(), 32);
        assert_eq!(latency.replaced, 99);
        latency.complete(99, now + Duration::from_millis(1250));
        assert_eq!(latency.last, Some(Duration::from_millis(1250)));
        assert_eq!(latency.submitted.keys().copied().collect::<Vec<_>>(), vec![100]);
        latency.complete(101, now + Duration::from_secs(2));
        assert_eq!(latency.last, None, "A discarded or unknown submission has no invented latency");
        assert!(latency.submitted.is_empty());
    }
    #[test]
    fn continuous_speech_emits_first_at_six_seconds_without_shortening_the_quality_window() {
        let mut segmenter = Segmenter::default();
        for _ in 0..LIMIT / FRAME - 1 { assert!(segmenter.push(&[500; FRAME]).is_empty()); }
        let emitted = segmenter.push(&[500; FRAME]);
        assert_eq!(emitted.len(), 1);
        assert_eq!(emitted[0].samples.len(), LIMIT);
        assert!(!emitted[0].overlaps_previous);
    }
    #[test]
    fn input_progress_distinguishes_quiet_pcm_and_never_counts_retained_overlap_twice() {
        let mut segmenter=Segmenter::default();
        for _ in 0..120 {assert!(segmenter.push(&[50;FRAME]).is_empty());}
        assert_eq!(segmenter.received_samples,12*RATE as u64);
        assert_eq!(segmenter.voiced_samples,0);
        let mut segments=Vec::new();
        for _ in 0..60 {segments.extend(segmenter.push(&[500;FRAME]));}
        assert_eq!(segments.len(),1);
        assert_eq!(segmenter.received_samples,18*RATE as u64);
        assert_eq!(segmenter.voiced_samples,6*RATE as u64);
        for _ in 0..10 {segmenter.push(&[0;FRAME]);}
        assert_eq!(segmenter.voiced_samples,6*RATE as u64);
    }
    #[test]
    fn silence_has_no_segments_and_speech_flushes_after_pause() {
        let mut s = Segmenter::default();
        for _ in 0..100 { assert!(s.push(&[0; FRAME]).is_empty()); }
        assert!(s.samples.is_empty()); assert!(s.lead.len() <= RATE / 5);
        for _ in 0..12 { assert!(s.push(&[500; FRAME]).is_empty()); }
        let mut output = Vec::new();
        for _ in 0..6 { output.extend(s.push(&[0; FRAME])); }
        assert_eq!(output.len(),1); assert!(output[0].samples.len() <= LIMIT); assert!(s.samples.is_empty());
    }
    #[test]
    fn continuous_speech_is_bounded_and_overlaps_at_cuts() {
        let mut s = Segmenter::default(); let mut count=0;
        for _ in 0..300 {
            for segment in s.push(&[700; FRAME]) { assert!(segment.samples.len() <= LIMIT + FRAME); count+=1; }
            assert!(s.samples.len() < LIMIT); assert!(s.lead.len() <= RATE/5);
        }
        assert!(count >= 4);
    }
    #[test]
    fn overlap_merging_keeps_new_speech_and_bounds_utf8() {
        let mut transcript = "Possiamo fissare la riunione".to_string();
        assert_eq!(merge(&mut transcript,"la riunione domani mattina",true),"domani mattina");
        assert_eq!(merge(&mut transcript,"domani mattina",true),"");
        assert_eq!(merge(&mut transcript,"domani mattina",false),"domani mattina");
        merge(&mut transcript,&"è ".repeat(10000),false);
        assert!(transcript.len() <= 16384); assert!(std::str::from_utf8(transcript.as_bytes()).is_ok());
    }
    #[test]
    fn overlapping_sentence_punctuation_does_not_duplicate_boundary_words() {
        let mut raw="Don't invalidate iterators.".to_string();
        assert_eq!(merge(&mut raw,"invalidate iterators, when capacity is sufficient.",true),"when capacity is sufficient.");
        assert_eq!(raw,"Don't invalidate iterators.\nwhen capacity is sufficient.");
        let mut mixed="Non copiare il valore.".to_string();
        assert_eq!(merge(&mut mixed,"il valore, use std::move instead.",true),"use std::move instead.");
        assert!(mixed.starts_with("Non copiare il valore."));
        let mut apostrophe="Explain why they don't.".to_string();
        assert_eq!(merge(&mut apostrophe,"they don't, even in C++.",true),"even in C++.");
        let mut unicode="Conserva la proprietà.".to_string();
        assert_eq!(merge(&mut unicode,"la proprietà, senza copiarla.",true),"senza copiarla.");
    }
    #[test]
    fn punctuation_overlap_never_normalizes_code_numbers_negations_or_single_word_replies() {
        for (old,next) in [
            ("Use std::move.","Use std::move instead."),
            ("Compare args...","Compare args now."),
            ("Call member()","Call member next."),
            ("Use operator++.","Use operator+ next."),
            ("Return value 1.","value 1 instead."),
            ("Return value -1.","value 1 instead."),
            ("We must delete objects.","not delete objects, even here."),
            ("No.","no, do not delete it."),
            ("A different word.","different words, follow."),
            ("Set value 'A'.","value 'a', not 'A'."),
            ("Use ID.","Use id, not ID."),
            ("Set A value.","Set a value, not A."),
            ("Set value 'A'.","value 'A', then stop."),
        ] {
            let mut raw=old.to_string();assert_eq!(merge(&mut raw,next,true),next,"{old} -> {next}");
            assert!(raw.starts_with(old));
        }
        let mut paused="Don't invalidate iterators.".to_string();
        assert_eq!(merge(&mut paused,"invalidate iterators, please.",false),"invalidate iterators, please.");
    }
    #[test]
    fn punctuation_overlap_respects_sealed_questions_and_reader_rollover() {
        let now=Instant::now();let mut store=ReviewStore::default();let mut reader=ReaderTranscript::default();let mut raw=String::new();
        let first=merge(&mut raw,"Don't invalidate iterators.",false);reader.append(1,&first);store.append(1,first);
        store.begin(2,1,"fixed context","en",now).unwrap();reader.clear_through(2);
        assert!(store.take(1,now).unwrap().is_none(),"The sealed ASR barrier still waits for segment 2");
        let sealed=merge(&mut raw,"invalidate iterators, unless it reallocates.",true);
        assert_eq!(sealed,"unless it reallocates.");reader.append(2,&sealed);store.append(2,sealed);
        assert!(reader.text.is_empty());
        let request=store.take(2,now).unwrap().unwrap();
        assert_eq!(request.1,"Don't invalidate iterators.\nunless it reallocates.");
        let later=merge(&mut raw,"it reallocates, what about references?",true);
        assert_eq!(later,"what about references?");reader.append(3,&later);store.append(3,later);
        assert_eq!(reader.text,"what about references?");
        assert!(store.fail(2));assert_eq!(store.begin(3,3,"changed context","it",now).unwrap(),2);
        assert_eq!(store.take(3,now).unwrap().unwrap(),request);
        assert!(store.ack(2));store.begin(3,3,"fixed context","en",now).unwrap();
        assert_eq!(store.take(3,now).unwrap().unwrap().1,"what about references?");
        assert!(raw.starts_with("Don't invalidate iterators."));
    }
    #[test]
    fn short_acknowledgements_are_padded_instead_of_discarded() {
        let mut s = Segmenter::default();
        assert!(s.push(&[500; FRAME]).is_empty());
        let mut output = Vec::new();
        for _ in 0..6 { output.extend(s.push(&[0; FRAME])); }
        assert_eq!(output.len(),1); assert_eq!(output[0].samples.len(),RATE);
        assert!(!output[0].overlaps_previous);
    }
    #[test]
    fn a_pause_after_a_forced_cut_does_not_transcribe_silence_or_overlap_alone() {
        for voiced_frames in [55,60] {
            let mut segmenter=Segmenter::default();let mut output=Vec::new();
            for _ in 0..voiced_frames {output.extend(segmenter.push(&[500;FRAME]));}
            for _ in voiced_frames..60 {output.extend(segmenter.push(&[0;FRAME]));}
            assert_eq!(output.len(),1,"One six-second segment was emitted");
            for _ in 0..10 {assert!(segmenter.push(&[0;FRAME]).is_empty(),"Old overlap is not fresh speech");}
            assert!(segmenter.samples.is_empty());
            // A genuinely new short acknowledgement still reaches transcription.
            assert!(segmenter.push(&[500;FRAME]).is_empty());
            let mut fresh=Vec::new();for _ in 0..6 {fresh.extend(segmenter.push(&[0;FRAME]));}
            assert_eq!(fresh.len(),1);assert!(!fresh[0].overlaps_previous);
        }
    }
    #[test]
    fn silent_overlap_does_not_erase_a_genuinely_repeated_no() {
        let mut segmenter=Segmenter::default();let mut first=Vec::new();
        for _ in 0..55 {first.extend(segmenter.push(&[500;FRAME]));}
        for _ in 0..5 {first.extend(segmenter.push(&[0;FRAME]));}
        assert_eq!(first.len(),1);assert!(segmenter.samples.iter().all(|sample|*sample==0));
        // New speech arrives immediately after the forced cut, before the old
        // quiet interval has had another chance to flush the retained tail.
        assert!(segmenter.push(&[500;FRAME]).is_empty());
        let mut next=Vec::new();for _ in 0..6 {next.extend(segmenter.push(&[0;FRAME]));}
        assert_eq!(next.len(),1);assert!(!next[0].overlaps_previous);
        let mut transcript="No".to_string();
        assert_eq!(merge(&mut transcript,"no",next[0].overlaps_previous),"no");
        assert_eq!(transcript,"No\nno");
    }
    #[test]
    fn manual_seal_flushes_fresh_tail_once_and_keeps_overlap_for_continued_speech(){
        let mut segmenter=Segmenter::default();
        segmenter.push(&[500;FRAME*3]);
        let first=segmenter.seal().unwrap();assert_eq!(first.samples.len(),RATE);assert!(!first.overlaps_previous);
        assert!(segmenter.seal().is_none(),"Old overlap alone must not be sent again");
        segmenter.push(&[600;FRAME*2]);
        let next=segmenter.seal().unwrap();assert!(next.overlaps_previous);
        assert!(segmenter.seal().is_none());
        let mut quiet=Segmenter::default();quiet.push(&[0;FRAME*4]);assert!(quiet.seal().is_none());
        let mut short=Segmenter::default();short.push(&[500;RATE*8/100]);
        assert!(short.seal().is_some(),"The key must not discard a fresh 80 ms word tail");assert!(short.seal().is_none());
    }
    #[test]
    fn strict_fifo_does_not_submit_or_complete_a_second_job_before_poll(){
        let mut queue=SegmentQueue::default();
        for id in 1..=4{queue.push(id,Segment{samples:vec![1;RATE],overlaps_previous:false}).unwrap();}
        assert!(queue.push(5,Segment{samples:vec![1;RATE],overlaps_previous:false}).is_err());
        assert_eq!(queue.ready().unwrap().id,1);assert!(queue.ready().is_none());
        assert!(queue.complete(2).is_err());assert_eq!(queue.inflight,Some(1));
        queue.complete(1).unwrap();assert_eq!(queue.ready().unwrap().id,2);
    }
    #[test]
    fn review_waits_for_tail_excludes_later_words_and_retry_keeps_frozen_snapshot(){
        let now=Instant::now();let mut store=ReviewStore::default();
        store.append(1,"First part".into());
        assert_eq!(store.begin(2,1,"context at key","en",now).unwrap(),2);
        assert!(store.take(1,now).unwrap().is_none());
        store.append(2,"final words?".into());store.append(3,"Next question".into());
        let ready=store.take(3,now).unwrap().unwrap();assert_eq!(ready,(2,"First part\nfinal words?".into(),"context at key".into(),"en".into()));
        assert!(store.take(3,now).unwrap().is_none());assert!(!store.ack(3));
        assert!(store.fail(2));assert!(store.take(3,now).unwrap().is_none(),"Failure must not auto-retry");
        assert_eq!(store.begin(3,3,"changed context","it",now).unwrap(),2);
        assert_eq!(store.take(3,now).unwrap().unwrap(),ready);
        assert!(store.ack(2));assert_eq!(store.units.len(),1);assert_eq!(store.units[0].id,3);
        store.begin(3,3,"new context","en",now).unwrap();assert_eq!(store.take(3,now).unwrap().unwrap().1,"Next question");
    }
    #[test]
    fn reader_rolls_over_before_late_asr_and_keeps_new_speech_during_reply_and_retry(){
        let now=Instant::now();let mut store=ReviewStore::default();let mut reader=ReaderTranscript::default();let mut raw=String::new();
        let first=merge(&mut raw,"Explain unique_ptr",false);reader.append(1,&first);store.append(1,first);
        // The key seals segment 2 before its ASR result exists.
        let boundary=store.begin(2,1,"","en",now).unwrap();reader.clear_through(boundary);
        assert!(reader.text.is_empty());assert!(store.take(1,now).unwrap().is_none());
        let tail=merge(&mut raw,"unique_ptr ownership?",true);reader.append(2,&tail);store.append(2,tail);
        assert!(reader.text.is_empty(),"Late sealed text belongs only to the sent question");
        // New speech arrives while the same reply is still in flight. Keeping
        // raw history removes overlap without resurrecting its old words.
        let next=merge(&mut raw,"ownership? And shared_ptr?",true);assert_eq!(next,"And shared_ptr?");
        reader.append(3,&next);store.append(3,next);
        let ready=store.take(3,now).unwrap().unwrap();assert_eq!(ready.1,"Explain unique_ptr\nownership?");
        assert_eq!(reader.text,"And shared_ptr?");assert!(raw.contains("Explain unique_ptr"));
        assert!(store.fail(boundary));
        let retry=store.begin(3,3,"","en",now).unwrap();reader.clear_through(retry);
        assert_eq!(reader.text,"And shared_ptr?","A retry must not consume the next question");
        assert_eq!(store.take(3,now).unwrap().unwrap(),ready);assert!(store.ack(boundary));
        let second=store.begin(3,3,"","en",now).unwrap();reader.clear_through(second);
        assert!(reader.text.is_empty());assert_eq!(store.take(3,now).unwrap().unwrap().1,"And shared_ptr?");
    }
    #[test]
    fn rejected_review_keeps_reader_and_unicode_reader_storage_stays_bounded(){
        let now=Instant::now();let mut reader=ReaderTranscript::default();let mut store=ReviewStore::default();
        reader.append(1,"Text remains visible");
        if let Ok(boundary)=store.begin(0,0,"","en",now){reader.clear_through(boundary);}
        assert_eq!(reader.text,"Text remains visible");
        reader.append(2,&"è🙂".repeat(10_000));
        assert!(reader.text.len()<=16_384);assert!(reader.text.ends_with("è🙂"));
        reader.clear_through(2);reader.append(2,"late sealed words");reader.append(3,"Next question");
        assert_eq!(reader.text,"Next question");
    }
    #[test]
    fn review_deadline_empty_and_overflow_fail_without_partial_upload(){
        let now=Instant::now();let mut store=ReviewStore::default();store.begin(1,0,"","en",now).unwrap();
        assert!(store.take(0,now+REVIEW_WAIT).is_err());assert!(store.retryable());
        assert!(store.take(0,now+REVIEW_WAIT).unwrap().is_none());
        store.begin(1,0,"","it",now+REVIEW_WAIT).unwrap();assert!(store.take(1,now+REVIEW_WAIT).is_err());assert!(store.request.is_none());
        assert!(store.append(2,"a".repeat(MAX_REVIEW_BYTES)));assert!(!store.append(3,"missing".into()));
        assert_eq!(store.bytes,MAX_REVIEW_BYTES);assert!(store.begin(3,3,"","en",now).is_err());
        assert!(store.begin(2,3,"","en",now).is_ok());assert_eq!(store.take(3,now).unwrap().unwrap().1.len(),MAX_REVIEW_BYTES);
        assert!(store.ack(2));assert!(store.begin(3,3,"","en",now).is_err(),"Future gap cannot be silently erased by older success");
        let mut units=ReviewStore::default();for id in 1..=MAX_REVIEW_UNITS{assert!(units.append(id as u64,"x".into()));}
        assert!(!units.append(MAX_REVIEW_UNITS as u64+1,"x".into()));assert_eq!(units.units.len(),MAX_REVIEW_UNITS);
    }

    #[test]
    fn request_permission_admits_audio_still_outside_session_but_empty_begin_sends_nothing(){
        let now=Instant::now();let mut store=ReviewStore::default();
        assert!(store.allows_request(),"The key must drain fresh AudioMonitor PCM before testing for words");
        assert!(store.begin(0,0,"","en",now).is_err());assert!(store.request.is_none());
        assert!(store.allows_request(),"A rejected empty press must not disable the next real question");
        store.append(1,"Short first question?".into());store.begin(1,1,"","en",now).unwrap();
        assert!(!store.allows_request());assert!(store.take(1,now).unwrap().is_some());assert!(store.ack(1));
        assert!(store.units.is_empty());assert!(store.allows_request(),"Post-ack audio may still be waiting in AudioMonitor");
        store.overflow_from=Some(2);assert!(!store.allows_request());
    }

}

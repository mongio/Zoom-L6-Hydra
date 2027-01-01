mod math; mod voice; use voice::*;
fn main(){
  let pick=|x:&[(usize,f32)]|{let mut k=[0.33,0.0,0.5,0.5,1.0,0.0];for (i,v) in x{k[*i]=*v}k};
  let name=["legno","vetro","campana","gong"];let tn=["martelletto","feltro","soffio","archetto"];
  let run=|k:[f32;6],note:u32,len:f32,secs:f32,every:f32,n:usize,hold:bool|{let mut v:Box<Voices<6>>=unsafe{Box::new(core::mem::zeroed())};let (mut l,mut r)=([0f32;64],[0f32;64]);let mut o:Vec<f32>=vec![];let b=(secs*750.)as usize;let mut step=0;
    for i in 0..b{let t=i as f32/750.;if t>=step as f32*every&&(every<99.||step==0){for m in 0..n{v.strike(m,note+m as u32*50*(if n>1{1}else{0}),len,1.0)}step+=1}
      let h=if hold&&t>1.0{63}else{0}; if v.render(&k,h,12,&mut l,&mut r){for j in 0..64{o.push(l[j]);o.push(r[j])}}else{o.extend([0f32;128])}}o};
  let show=|t:String,o:&[f32]|{let pk=o.iter().fold(0f32,|a,b|a.max(b.abs()));let rms=|a:usize,b:usize|{let s=&o[a.min(o.len())..b.min(o.len())];(s.iter().map(|x|x*x).sum::<f32>()/s.len().max(1)as f32).sqrt()};
    let bad=o.iter().any(|x|!x.is_finite());let jump=o.windows(3).fold(0f32,|a,w|a.max((w[2]-w[0]).abs()));
    println!("{t:34} pk {pk:.3} jump {jump:.3} rms@ .05 {:.4} .5 {:.4} 1.5 {:.4} 3 {:.4} 6 {:.4} {}",rms(0,9600),rms(38400,57600),rms(134400,153600),rms(280000,300000),rms(560000,570000),if bad{"NAN!"}else{""})};
  for (m,mn) in name.iter().enumerate(){for (t,n2) in tn.iter().enumerate(){for note in [360u32,600,840]{let k=pick(&[(0,m as f32/3.),(1,t as f32/3.)]);show(format!("{mn} {n2} {note}"),&run(k,note,2.0,7.0,1e9,1,false))}}}
  for (i,nm) in ["materia","tocco","coda","luce","fedelta","usura"].iter().enumerate(){for x in [0f32,0.5,1.0]{show(format!("{nm} {x}"),&run(pick(&[(i,x)]),570,2.0,7.0,1e9,1,false))}}
  for t in 0..4{show(format!("sei voci fitte, {}",tn[t]),&run(pick(&[(0,1.0),(1,t as f32/3.),(2,1.0),(3,1.0)]),360,25.0,7.0,0.25,6,false))}
  show("sospeso".into(),&run(pick(&[]),570,1.0,7.0,1e9,1,true));
  // spettro e intonazione
  let o=run(pick(&[]),690,4.0,4.0,1e9,1,false);let mut best=(0f32,0f32);let mut f=430.;while f<450.{let (mut a,mut b)=(0f64,0f64);for i in 0..96000{let w=2.*std::f64::consts::PI*f as f64*i as f64/48000.;a+=o[2*i+9600] as f64*w.cos();b+=o[2*i+9600] as f64*w.sin()}let m=(a*a+b*b).sqrt() as f32;if m>best.1{best=(f,m)}f+=0.1}println!("la4 = {:.1}",best.0);
  let mut v:Box<Voices<6>>=unsafe{Box::new(core::mem::zeroed())};let (mut l,mut r)=([0f32;64],[0f32;64]);for m in 0..6{v.strike(m,400+m as u32*40,20.,1.)}let t=std::time::Instant::now();for _ in 0..7500{v.render(&pick(&[(1,0.9)]),0,12,&mut l,&mut r);}println!("10 s pieno in {:?}; stato {} byte",t.elapsed(),core::mem::size_of::<Voices<6>>());

 for (m,mn) in name.iter().enumerate(){for (t,n2) in tn.iter().enumerate(){show(format!("F0 {mn} {n2}"),&run(pick(&[(4,0.0),(0,m as f32/3.),(1,t as f32/3.)]),600,2.0,7.0,1e9,1,false))}}
 let t=std::time::Instant::now();for m in 0..6{v.strike(m,400+m as u32*40,20.,1.)}for _ in 0..7500{v.render(&pick(&[(1,0.9),(4,0.0)]),0,12,&mut l,&mut r);}println!("10 s nudo in {:?}",t.elapsed());
}
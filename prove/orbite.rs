#![allow(dead_code)]
#[path="../patches/l6-extended/l6/src/octo/math.rs"] mod math;
#[path="../patches/l6-extended/l6/src/orbite/engine.rs"] mod engine;
use engine::*;
const DT:f32=64.0/48000.0;
fn o(speed:i32,hits:i32,luck:i32,pull:i32)->Orbit{[speed,0,64,40,hits,luck,pull,1]}
fn run<const N:usize>(orb:[Orbit;N],start:[f32;N],secs:f32,held:u32)->([u32;N],[f32;N]){let mut t:Turns<N>=unsafe{core::mem::zeroed()};t.at=start;let mut c=[0;N];for _ in 0..(secs/DT) as u32{t.go(&orb,held,DT,&mut|n,_|c[n]+=1);} (c,t.at)}
fn main(){
 for s in [1,20,40,63]{print!("{:.2}s ",1.0/turns(s));} println!("durate {:.3} {:.2} {:.1}",seconds(0),seconds(64),seconds(127));
 // conta esatta: ogni velocita', avanti e indietro, ogni numero di colpi
 let mut bad=0; for s in -63..=63{for h in 1..=9{let secs=if s==0{5.0}else{(6.3/turns(s).abs()).max(5.0)};let (c,_)=run([o(s,h,0,0)],[0.05],secs,0);
   let n=(secs/DT) as u32 as f64*DT as f64;let go=turns(s) as f64*n;let f=|x:f64|((0.05+x)*h as f64).floor();let want=(f(go)-f(0.0)).abs();if (c[0] as f64-want).abs()>1.0{bad+=1;println!("s{s} h{h} {} attesi {want}",c[0]);}}} println!("conteggi sbagliati {bad}");
 // attrazione: insieme; repulsione: sparsi
 let near=|a:&[f32]|{let(mut x,mut y)=(0.0f32,0.0f32);for p in a{x+=(p*6.28318).cos();y+=(p*6.28318).sin();}(x*x+y*y).sqrt()/a.len() as f32};
 let sp=[40,39,39,40,40,38];let st=[0.1,0.3,0.5,0.7,0.9,0.6];
 for p in [0,10,35,50,-30,-50]{let mut orb=[o(40,1,0,p);6];for i in 0..6{orb[i][0]=sp[i];}let (c,a)=run(orb,st,60.0,0);println!("attrazione {p}: vicinanza {:.2} colpi {c:?}",near(&a));}
 let (c,a)=run([o(40,1,0,35);8],[0.0,0.1,0.2,0.3,0.4,0.5,0.6,0.7],60.0,0);println!("otto giri: {:.2} {c:?}",near(&a));
 println!("fermi con la mano {:?}",run([o(50,3,0,50);6],st,10.0,0b111111));
 for l in [0,50,100]{let (c,_)=run([o(63,4,l,0)],[0.0],60.0,0);println!("caso {l}: {} su 960",c[0]);}
 let mut b:Burst=unsafe{core::mem::zeroed()};for len in [0.05,1.0,10.0]{b.start(len,1.0);let mut m=0.0f32;let mut half=0.0;let k=(len*3.0/DT) as u32;for i in 0..k{let(_,e)=b.go(DT);m=m.max(e);if i==k/3{half=e}}println!("inviluppo {len}: massimo {m:.2}, a fine durata {half:.2}, poi {:.4}",b.env);}
 let mut lo=9999;let mut hi=0;for s in 0..31{for t in 0..12{let mut was=0;for v in 0..=127{let p=pitch(s,t,v);assert!(p>=was);was=p;lo=lo.min(p);hi=hi.max(p);}}}println!("note da {lo} a {hi} decimi");
 for s in [0,7,22,27,28,29]{println!("scala {s}: {:?}",(0..=127).step_by(9).map(|v|pitch(s,9,v)).collect::<Vec<_>>());}
 let t=std::time::Instant::now();let mut x:Turns<8>=unsafe{core::mem::zeroed()};let orb=[o(30,3,20,20);8];let mut c=0;for _ in 0..200000{x.go(&orb,0,DT,&mut|_,_|c+=1);}println!("{:.0} ns a blocco, {c}",t.elapsed().as_nanos() as f64/200000.0);
}

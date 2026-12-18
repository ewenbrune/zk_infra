//! Côté CI : lit le code et les tests secrets, écrit une preuve que les tests passent.
//! Usage : prouveur <code> <tests> <fichier.preuve>

use langage::Public;
use methodes::{INTERPRETE_ELF, INTERPRETE_ID};
use risc0_zkvm::{default_prover, sha::Digest, ExecutorEnv, ProverOpts};
use std::{env, error::Error, fs, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [code, tests, sortie] = &arguments[..] else {
        return Err("usage : prouveur <code> <tests> <fichier.preuve>".into());
    };
    let entrees = ExecutorEnv::builder()
        .segment_limit_po2(19) // morceaux plus petits : moins de mémoire
        .write(&fs::read_to_string(code)?)?
        .write(&fs::read_to_string(tests)?)?
        .build()?;

    let debut = Instant::now();
    let resultat = default_prover().prove_with_opts(entrees, INTERPRETE_ELF, &ProverOpts::succinct())?;
    let duree = debut.elapsed();

    let public: Public = resultat.receipt.journal.decode()?;
    let octets = bincode::serialize(&resultat.receipt)?;
    fs::write(sortie, &octets)?;
    println!("preuve en {:.1} s, {} ko, {} cycles", duree.as_secs_f64(), octets.len() / 1000, resultat.stats.total_cycles);
    println!("programme {}", Digest::from(INTERPRETE_ID));
    println!("code      {}", hex::encode(public.hash_code));
    println!("tests     {}", hex::encode(public.hash_tests));
    Ok(())
}

//! Côté auditeur : affiche l'empreinte du compilateur Logo construit sur cette machine, après relecture.
//! C'est elle qu'on installe sur la machine de déploiement, jamais celle qu'annonce la CI.

fn main() {
    println!("{}", risc0_zkvm::sha::Digest::from(methodes::COMPILATEUR_ID));
}

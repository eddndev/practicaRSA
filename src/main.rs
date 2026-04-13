use rsa::{Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey};
use serde::{Serialize, Deserialize};
use std::fs::File;

#[derive(Serialize, Deserialize)]
struct KeyPair {
    public_key: RsaPublicKey,
    private_key: RsaPrivateKey,
}

fn main() {
    let (priv_key, pub_key) = generateKey();
    println!("Public key: {:?}", pub_key);
    println!("Private key: {:?}", priv_key);
    
    let alicia_keys = KeyPair {
        public_key: pub_key,
        private_key: priv_key,
    };
    let alicia_file = File::create("alicia.json").expect("failed to create alicia.json");
    serde_json::to_writer_pretty(alicia_file, &alicia_keys).expect("failed to write alicia keys");

    let (priv_key_2, pub_key_2) = generateKey();
    println!("Public key 2: {:?}", pub_key_2);
    println!("Private key 2: {:?}", priv_key_2);
    
    let betito_keys = KeyPair {
        public_key: pub_key_2,
        private_key: priv_key_2,
    };
    let betito_file = File::create("betito.json").expect("failed to create betito.json");
    serde_json::to_writer_pretty(betito_file, &betito_keys).expect("failed to write betito keys");
}

fn generateKey() -> (RsaPrivateKey, RsaPublicKey) {
    let mut rng = rand::thread_rng(); // rand@0.8
    let bits = 2048;
    let priv_key = RsaPrivateKey::new(&mut rng, bits).expect("failed to generate a key");
    let pub_key = RsaPublicKey::from(&priv_key);
    (priv_key, pub_key)
}

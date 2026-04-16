#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, 
    Address, Env, String, Symbol, Vec
};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Resource {
    id: u64,
    owner: Address,
    name: String,
    description: String,
    price_per_use: i128, // Biaya sewa/pakai (dalam unit terkecil asset)
    is_available: bool,
}

const RESOURCE_DATA: Symbol = symbol_short!("RES_DATA");

#[contract]
pub struct KoperasiContract;

#[contractimpl]
impl KoperasiContract {

    // 1. Mendaftarkan alat/resource baru ke Koperasi
    pub fn register_resource(env: Env, owner: Address, name: String, description: String, price: i128) -> u64 {
        // Pastikan yang mendaftarkan adalah pemilik aslinya
        owner.require_auth();

        let mut resources: Vec<Resource> = env.storage().instance().get(&RESOURCE_DATA).unwrap_or(Vec::new(&env));
        
        let id = env.prng().gen::<u64>();
        let new_resource = Resource {
            id,
            owner,
            name,
            description,
            price_per_use: price,
            is_available: true,
        };
        
        resources.push_back(new_resource);
        env.storage().instance().set(&RESOURCE_DATA, &resources);
        
        id
    }

    // 2. Melihat semua daftar alat yang bisa dipinjam di komunitas
    pub fn list_resources(env: Env) -> Vec<Resource> {
        env.storage().instance().get(&RESOURCE_DATA).unwrap_or(Vec::new(&env))
    }

    // 3. Menghapus resource (Hanya bisa dilakukan oleh pemilik)
    pub fn remove_resource(env: Env, owner: Address, id: u64) -> String {
        owner.require_auth();

        let mut resources: Vec<Resource> = env.storage().instance().get(&RESOURCE_DATA).unwrap_or(Vec::new(&env));
        let mut found = false;
        let mut index_to_remove = 0;

        for i in 0..resources.len() {
            let res = resources.get(i).unwrap();
            if res.id == id {
                // Security Check: Pastikan yang mau hapus adalah owner-nya
                if res.owner != owner {
                    return String::from_str(&env, "Bukan pemilik aset!");
                }
                index_to_remove = i;
                found = true;
                break;
            }
        }

        if found {
            resources.remove(index_to_remove);
            env.storage().instance().set(&RESOURCE_DATA, &resources);
            return String::from_str(&env, "Aset berhasil ditarik dari koperasi");
        }

        String::from_str(&env, "Aset tidak ditemukan")
    }

    // 4. Update status ketersediaan (Misal: printer lagi rusak atau lagi dipakai)
    pub fn update_availability(env: Env, owner: Address, id: u64, status: bool) {
        owner.require_auth();
        let mut resources: Vec<Resource> = env.storage().instance().get(&RESOURCE_DATA).unwrap_or(Vec::new(&env));
        
        for i in 0..resources.len() {
            let mut res = resources.get(i).unwrap();
            if res.id == id && res.owner == owner {
                res.is_available = status;
                resources.set(i, res);
                env.storage().instance().set(&RESOURCE_DATA, &resources);
                break;
            }
        }
    }
}
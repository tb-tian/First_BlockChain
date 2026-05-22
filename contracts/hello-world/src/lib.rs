#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

#[contract]
pub struct CertificateContract;

#[contractimpl]
impl CertificateContract {
    // Hàm cấp chứng chỉ cho sinh viên
    pub fn issue(env: Env, admin: Address, student: Address, course: Symbol) {
        // Yêu cầu admin phải ký giao dịch để xác thực quyền
        admin.require_auth(); 
        
        // Lưu thông tin sinh viên và tên khóa học vào blockchain vĩnh viễn
        env.storage().persistent().set(&student, &course);
    }

    // Hàm kiểm tra/xác thực chứng chỉ của sinh viên
    pub fn verify(env: Env, student: Address) -> Symbol {
        // Tìm trong dữ liệu xem sinh viên này có chứng chỉ không. 
        // Nếu không có, trả về chữ "NONE"
        env.storage().persistent().get(&student).unwrap_or(symbol_short!("NONE"))
    }
}
//! Users Module
//!
//! DDD module สำหรับบัญชีผู้ใช้ + สิทธิ์ระดับ module (`users` table)
//!
//! API (`/api/users`, admin เท่านั้น — guard ที่ `auth::require_module`):
//! * `GET    /`            รายการผู้ใช้ (แบ่งหน้า + search)
//! * `GET    /meta`        role/module ที่ระบบรองรับ
//! * `POST   /`            สร้างผู้ใช้
//! * `GET    /:id`         ดูผู้ใช้
//! * `PUT    /:id`         แทนที่ role/modules/employee/สถานะ
//! * `PUT    /:id/password` ตั้งรหัสผ่านใหม่
//! * `DELETE /:id`         ปิดใช้งานบัญชี (soft delete)

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::{
    CreateUserCommand, ListUsersQuery, ModuleOption, ResetPasswordCommand, UpdateUserCommand,
    UserMetaResponse, UserResponse, UsersService,
};
pub use domain::{
    DomainError as UsersDomainError, User, UserRepository, ADMIN_ROLE, KNOWN_MODULES, KNOWN_ROLES,
    READONLY_ROLE,
};
pub use infrastructure::db::{find_active_by_username, touch_last_login};
pub use infrastructure::PostgresUserRepository;
pub use presentation::create_router;

mod service {
    pub mod client {
        pub mod abort;
        pub mod active;
        pub mod login;
        pub mod register_subscription;
        pub mod refresh;
        pub mod register;
        pub mod update;
        pub mod error_leak;
        pub mod delete;
    }
    pub mod crypto {
        pub mod encrypt_password;
        pub mod export_keys;
        pub mod match_password;
    }

}
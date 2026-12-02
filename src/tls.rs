/// Selects the process-wide TLS provider before any network client is created.
pub fn initialize() {
    // Voice WebSockets use Rustls' process default. Dependencies enable both backends,
    // so feature-based auto-selection is ambiguous. Preserve any existing selection.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

#[cfg(test)]
mod tests {
    #[test]
    fn voice_tls_can_build_with_both_crypto_backends_enabled() {
        const CHILD: &str = "CALL_RECORDER_TLS_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            assert!(rustls::crypto::CryptoProvider::get_default().is_none());
            super::initialize();
            let _ = rustls::ClientConfig::builder()
                .with_root_certificates(rustls::RootCertStore::empty())
                .with_no_client_auth();
            return;
        }
        // TLS initialization is process-global. An isolated child reproduces first use,
        // regardless of providers installed by other network tests in the suite.
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tls::tests::voice_tls_can_build_with_both_crypto_backends_enabled",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "first voice TLS configuration failed:\n{}",
            String::from_utf8_lossy(&output.stdout).to_string()
                + &String::from_utf8_lossy(&output.stderr)
        );
    }
}

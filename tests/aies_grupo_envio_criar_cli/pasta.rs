use std::fs;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Pasta(pub(super) PathBuf);
impl Pasta {
    pub(super) fn nova() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let pasta =
            std::env::temp_dir().join(format!("aies-grupo-criar-{}-{nanos}", std::process::id()));
        fs::create_dir(&pasta).unwrap();
        Self(pasta)
    }

    pub(super) fn indice_da_lupa(&self) -> PathBuf {
        let diretorio = self.0.join("lupa");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&diretorio)
            .unwrap();
        diretorio.join("indice.sqlite3")
    }

    pub(super) fn privado(&self, nome: &str, conteudo: &str) -> PathBuf {
        let caminho = self.0.join(nome);
        fs::write(&caminho, conteudo).unwrap();
        fs::set_permissions(&caminho, fs::Permissions::from_mode(0o600)).unwrap();
        caminho
    }
}
impl Drop for Pasta {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

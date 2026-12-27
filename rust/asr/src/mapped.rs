//! Reuse exactly matching, uncompressed FP16 storages inside the verified
//! TorchScript archive. CPU tensors retain their parent mapping. MAP_PRIVATE
//! keeps the source immutable and permits the OS to evict the weight pages.
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
    os::fd::AsRawFd,
    path::Path,
};
use tch::{CModule, Device, Kind, Tensor};
use zip::{CompressionMethod, ZipArchive};

const MIN_STORAGE: u64 = 128 * 1024;
const ENCODER_SHA: &str = "3bfe8767dbc0860d5de1f6573bc8da75bfa9e218b7b4f2be1ca30fbebc62413f";

pub fn load(path: &Path) -> Result<(CModule, usize)> {
    let file = File::open(path)?;
    let path = format!("/proc/self/fd/{}", file.as_raw_fd());
    let size = i64::try_from(file.metadata()?.len())?;
    let _guard = tch::no_grad_guard();
    let mut hasher = Sha256::new();
    std::io::copy(&mut BufReader::new(File::open(&path)?), &mut hasher)?;
    ensure!(
        format!("{:x}", hasher.finalize()) == ENCODER_SHA,
        "different encoder"
    );
    let mut archive = ZipArchive::new(BufReader::new(File::open(&path)?))?;
    let mut by_hash = HashMap::new();
    let mut buf = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index_raw(i)?;
        if entry.compression() != CompressionMethod::Stored
            || entry.size() < MIN_STORAGE
            || !entry.name()?.starts_with("encoder/data/")
        {
            continue;
        }
        let offset = i64::try_from(entry.data_start().context("missing archive offset")?)?;
        buf.clear();
        entry.read_to_end(&mut buf)?;
        by_hash.insert(Sha256::digest(&buf), offset);
    }
    let module = CModule::load(&path)?;
    let mapping = Tensor::f_from_file(&path, false, size, (Kind::Uint8, Device::Cpu))?;
    let mut replaced = 0;
    for (_, mut tensor) in module.named_parameters()? {
        if tensor.kind() != Kind::Half
            || !tensor.is_contiguous()
            || tensor.numel() * 2 < MIN_STORAGE as usize
        {
            continue;
        }
        let n = tensor.numel();
        buf.resize(n * 2, 0);
        tensor.f_copy_data_u8(&mut buf, n)?;
        let Some(&offset) = by_hash.get(&Sha256::digest(&buf)) else {
            continue;
        };
        let view = mapping
            .f_narrow(0, offset, (n * 2) as i64)?
            .f_view_dtype(Kind::Half)?
            .f_view(tensor.size().as_slice())?;
        ensure!(
            view.f_view_dtype(Kind::Int16)?
                .f_equal(&tensor.f_view_dtype(Kind::Int16)?)?,
            "different encoder storage"
        );
        tensor.f_set_data(&view)?;
        replaced += n * 2;
    }
    ensure!(
        replaced > 400 * 1024 * 1024,
        "missing encoder matrices ({replaced} bytes)"
    );
    Ok((module, replaced))
}

pub fn check_files(dir: &Path) -> Result<()> {
    for (name, expected) in [
        (
            "decoder.pt",
            "30946aeaf8c9c3349d13101e811b45e7eed39ef9996dc101636479869b302c79",
        ),
        (
            "joint.pt",
            "c8829dcdf8b606891660372d6a88770e0b3b36ffa4f093da3e62ed427a8882ef",
        ),
        (
            "config.json",
            "b4896facccfb3d29ca88b325eb7fcf829e74395fe778de11cc69881be8a37e12",
        ),
    ] {
        let mut hash = Sha256::new();
        std::io::copy(&mut BufReader::new(File::open(dir.join(name))?), &mut hash)?;
        ensure!(
            format!("{:x}", hash.finalize()) == expected,
            "invalid GigaAM {name}"
        );
    }
    Ok(())
}

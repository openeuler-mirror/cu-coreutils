use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Result as IoResult};
use std::path::Path;

/// 统一输入源（文件或标准输入）—— 原有实现，保持不变
pub enum InputSource {
    File(File),
    Stdin(io::Stdin),
}

impl InputSource {
    /// 从路径创建输入源，"-"表示标准输入
    pub fn from_path_or_stdin<P: AsRef<Path>>(path: P) -> IoResult<Self> {
        let path = path.as_ref();
        if path == Path::new("-") {
            Ok(Self::Stdin(io::stdin()))
        } else {
            File::open(path).map(Self::File)
        }
    }
}

impl Read for InputSource {
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        match self {
            Self::File(f) => f.read(buf),
            Self::Stdin(s) => s.read(buf),
        }
    }
}

/// 读取所有数据到内存（适合小文件）—— 原有实现，保持不变
pub fn read_all<R: Read>(mut reader: R) -> IoResult<Vec<u8>> {
    let mut buf = Vec::new();
    reader.read_to_end(&mut buf)?;
    Ok(buf)
}

/// 流式处理（适合大文件）—— 原有实现，保持不变
pub fn process_stream<R: Read, F>(mut reader: R, mut processor: F) -> IoResult<()>
where
    F: FnMut(&[u8]),
{
    let mut buf = [0u8; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        processor(&buf[..n]);
    }
    Ok(())
}

/// 带缓冲的输入源（支持 `BufRead`），专为 `cat` 设计
#[derive(Debug)]
pub enum BufferedInput {
    File(BufReader<File>),
    Stdin(BufReader<io::Stdin>),
}

impl BufferedInput {
    /// 从路径创建缓冲输入源，"-" 表示标准输入
    pub fn from_path_or_stdin<P: AsRef<Path>>(path: P) -> IoResult<Self> {
        let path = path.as_ref();
        if path == Path::new("-") {
            Ok(Self::Stdin(BufReader::new(io::stdin())))
        } else {
            File::open(path).map(|f| Self::File(BufReader::new(f)))
        }
    }
}

impl Read for BufferedInput {
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        match self {
            Self::File(r) => r.read(buf),
            Self::Stdin(r) => r.read(buf),
        }
    }
}

impl BufRead for BufferedInput {
    fn fill_buf(&mut self) -> IoResult<&[u8]> {
        match self {
            Self::File(r) => r.fill_buf(),
            Self::Stdin(r) => r.fill_buf(),
        }
    }

    fn consume(&mut self, amt: usize) {
        match self {
            Self::File(r) => r.consume(amt),
            Self::Stdin(r) => r.consume(amt),
        }
    }
}


/// 快速检查文件是否存在（避免 `cat` 中手动调用 `Path::exists`）
pub fn path_exists<P: AsRef<Path>>(path: P) -> bool {
    Path::new(path.as_ref()).exists()
}
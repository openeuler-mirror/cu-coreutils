# cu-coreutils

使用 Rust 语言重构的 Linux 操作系统核心工具集。

## 项目简介

使用Rust语言以更安全实现方式替代Linux原生coreutils工具集，提供面向运维、开发与自动化场景的更安全、更高效的核心工具组件，并保持命令行为、参数格式、输出结果与系统脚本的兼容。

## 特性

- ✅ **高性能**: 利用 Rust 的零成本抽象和高效内存管理
- ✅ **跨平台**: 支持各类 Unix-like 系统
- ✅ **类型安全**: Rust 的强类型系统确保编译时错误检测
- ✅ **模块化设计**: 每个命令都是独立的模块，易于维护和扩展
- ✅ **完整测试**: 每个命令都配有单元测试和集成测试

## 已实现的命令

| 类别       | 命令                                                                                                                                                                 |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **文件操作** | `cat`, `cp`, `mv`, `rm`, `mkdir`, `rmdir`, `touch`, `ln`, `link`, `unlink`, `chmod`, `chgrp`, `chown`, `install`, `mkdir`, `mktemp`, `mkfifo`, `mknod`             |
| **文本处理** | `wc`, `head`, `tail`, `cat`, `cut`, `paste`, `join`, `sort`, `uniq`, `comm`, `tr`, `expand`, `unexpand`, `fmt`, `fold`, `nl`, `tac`, `pr`, `printf`, `echo`, `yes` |
| **文件系统** | `ls`, `dir`, `vdir`, `pwd`, `df`, `du`, `stat`, `realpath`, `readlink`, `dirname`, `basename`, `pathchk`, `sync`, `mount`, `umount`                                |
| **系统信息** | `uname`, `hostname`, `hostid`, `uptime`, `who`, `whoami`, `users`, `groups`, `id`, `logname`, `tty`, `arch`, `nproc`, `seq`                                        |
| **进程管理** | `kill`, `nice`, `nohup`, `timeout`, `stdbuf`, `chroot`, `runcon`, `chcon`                                                                                          |
| **数据处理** | `cksum`, `sum`, `md5sum`, `base64`, `od`, `dd`, `shred`, `split`, `csplit`, `numfmt`, `factor`, `expr`, `tsort`, `shuf`, `ptx`                                     |
| **环境变量** | `env`, `printenv`                                                                                                                                                  |
| **时间日期** | `date`                                                                                                                                                             |
| **实用工具** | `sleep`, `true`, `false`, `test`, `printf`, `echo`, `yes`, `pinky`, `pathchk`, `truncate`                                                                          |

## 项目结构

```
cu-coreutils/
├── src/
│   ├── commands/          # 命令实现目录
│   │   ├── ls/           # ls 命令
│   │   ├── cat/          # cat 命令
│   │   ├── ...           # 其他命令
│   ├── lib/              # 公共库
│   │   ├── command.rs    # 命令注册框架
│   │   ├── fs/           # 文件系统工具
│   │   ├── io.rs         # IO 工具
│   │   └── math.rs       # 数学工具
│   └── main.rs           # 入口文件
├── Cargo.toml            # 项目配置
└── README.md             # 项目说明
```


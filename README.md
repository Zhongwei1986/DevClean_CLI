# DevClean

快速扫描和删除开发构建缓存的命令行工具。

## 安装

```bash
cargo build --release
```

## 使用

```bash
devclean                     # 扫描当前目录
devclean /path/to/project    # 扫描指定目录
devclean --dry-run           # 预览模式（不删除）
devclean --verbose           # 详细输出
```

## 支持的缓存类型

| 类型 | 目录 | 标记文件 |
|------|------|---------|
| Node.js | `node_modules` | `package.json` |
| Rust | `target` | `Cargo.toml` |
| Python | `__pycache__` | `setup.py`, `pyproject.toml` |
| Python venv | `.venv`, `venv` | `pyvenv.cfg` |
| Gradle | `.gradle` | `build.gradle` |
| Java/Maven | `build` | `build.gradle`, `pom.xml` |
| C/CMake | `build`, `cmake-build-debug`, `cmake-build-release` | `CMakeLists.txt` |

## 安全机制

- 只有存在标记文件时才删除对应缓存目录
- 删除前需要二次确认
- 支持干运行模式预览

## License

MIT

%define debug_package %{nil}
Name:           cu-coreutils
Version:        1.0.0
Release:        4
Summary:        Rust rewrite of GNU coreutils

License:        MIT
Source0:        %{name}.tar.gz
BuildRequires:  cargo

%description
Rust implementation of GNU coreutils with 98 utilities in one binary.
After installation, add aliases to your ~/.bashrc to use the commands.

%prep
%setup -q -n %{name}-%{version} -c

%build
cargo build --release --locked

%install
# 只安装主二进制文件，不创建符号链接
mkdir -p %{buildroot}/usr/bin
install -m 755 target/release/%{name} %{buildroot}/usr/bin/

# 安装alias文件到非自动执行位置
mkdir -p %{buildroot}/usr/share/%{name}/
install -m 0755 cu-coreutils.sh %{buildroot}/usr/share/%{name}/
install -m 0755 setup-aliases.sh %{buildroot}/usr/share/%{name}/
install -m 0755 uninstall.sh %{buildroot}/usr/share/%{name}/

%post
echo "To use cu-coreutils commands, run: '/usr/share/cu-coreutils/cu-coreutils.sh && source ~/.bashrc'"

%preun
if [ -f /usr/share/cu-coreutils/uninstall.sh ]; then
    bash /usr/share/cu-coreutils/uninstall.sh
fi
echo "Please relogin or open a new shell to let the uninstall work"

%files
# 明确列出每个文件，不要使用通配符 *
/usr/bin/%{name}
/usr/share/%{name}/cu-coreutils.sh
/usr/share/%{name}/setup-aliases.sh
/usr/share/%{name}/uninstall.sh

%changelog
* Tue May 20 2026 Dong Xiaohui <dongxh50@chinaunicom.cn> - 1.0.0-4
- Correct clippy warnings and modify README

* Wed Mar 18 2026 Dong Xiaohui <dongxh50@chinaunicom.cn> - 1.0.0-3
- Changed the activation method for cu-coreutils after installation.

* Wed Dec 10 2025 Dong Xiaohui <dongxh50@chinaunicom.cn> - 1.0.0-2
- Fixed tail command don't support -f option bug.

* Tue Nov 25 2025 Dong Xiaohui <dongxh50@chinaunicom.cn> - 1.0.0-1
- Fixed the bugs identified during testing.

* Mon Nov 17 2025 Dong Xiaohui <dongxh50@chinaunicom.cn> - 0.1.0-4
- Added unalias prompt when uninstall cu-coreutils.

* Sat Nov 08 2025 Cao Jingbo <caojb22@chinaunicom.cn> - 0.1.0-3
- Set alias to /etc/profile dir for all users.

* Fri Sep 19 2025 Wang Lin <wangl1185@chinaunicom.cn> - 0.1.0-1
- Initial package with alias setup in bashrc
- Removed symbolic links, using aliases instead

Name:           nexora
Version:        %{nexora_version}
Release:        1
Summary:        Nexora web browser
License:        MIT OR Apache-2.0
URL:            https://github.com/Dardcor/Nexora
Requires:       gtk3
Requires:       webkit2gtk4.1

%global debug_package %{nil}

%description
Nexora is a browser with a local Rust core and the system WebKitGTK engine.

%prep

%build

%install
install -Dm755 %{source_dir}/root/usr/bin/nexora %{buildroot}%{_bindir}/nexora
install -Dm644 %{source_dir}/root/usr/share/applications/com.dardcor.nexora.desktop %{buildroot}%{_datadir}/applications/com.dardcor.nexora.desktop
install -Dm644 %{source_dir}/root/usr/share/icons/hicolor/256x256/apps/com.dardcor.nexora.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/com.dardcor.nexora.png
install -Dm644 %{source_dir}/LICENSE-MIT %{buildroot}%{_datadir}/licenses/nexora/LICENSE-MIT

%files
%{_bindir}/nexora
%{_datadir}/applications/com.dardcor.nexora.desktop
%{_datadir}/icons/hicolor/256x256/apps/com.dardcor.nexora.png
%license %{_datadir}/licenses/nexora/LICENSE-MIT

%changelog

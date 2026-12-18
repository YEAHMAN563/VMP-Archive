# Building VMProtect 3.5.1 on Windows

Open `vmprotect.sln` in Visual Studio with Desktop development with C++,
a Windows 10 or Windows 11 SDK, and the .NET Framework 4.8 targeting pack.
Build from the solution so MSBuild applies its project configuration mappings.
The native projects use the Visual Studio installation's default MSVC toolset.
They prefer SDK 10.0.26100.0 when installed and otherwise use an installed
Windows 10-family SDK.

## GUI

Install the Qt 5.6.0 MSVC 2015 Win32 and x64 kits from the
[Qt archive](https://download.qt.io/new_archive/qt/5.6/5.6.0/).
Set `QTDIR` to the Qt version directory containing `msvc2015` and
`msvc2015_64` if it differs from `C:\Qt\Qt5.6.0\5.6`.
The x64 kit provides the code generators for both project architectures.

Release-style GUI builds use the matching `msvc2015_static` or
`msvc2015_static64` kit if it exists. Otherwise they use the matching shared
kit and deploy its Qt DLLs and plugins into the output directory.
The build also copies the architecture-matched VMProtect SDK DLL into the
output directory. Keep the executable, DLLs, and `platforms` subdirectory
together when moving a shared Qt build.

## Configuration and platform

Use **Win32** or **x64** for a native executable of that architecture.
**Mixed Platforms** uses the per-project mappings recorded in the solution.
**Any CPU** is a solution label for managed projects and can also select
architecture-specific native projects through explicit solution mappings.

Run `./Build-Matrix.ps1` from PowerShell to restore and build every solution
combination. To check a subset, pass filters such as
`./Build-Matrix.ps1 -Configuration Ultimate,Debug -Platform Win32,x64`.
The script prints the result for each combination and saves a separate log.

The Release-static solution mappings use the Ultimate user-mode tests.
The old mappings selected DriverDemo10 tests with user-mode project settings.
Lite builds include the GUI and omit the Ultimate console target, which
requires an entry point absent from the Lite core.

Driver configurations require WDK 7.1 headers and the legacy libraries
listed in [driver.props](vcproj/driver.props). Set `LegacyWdkRoot` if the
kit is installed somewhere other than `C:\WinDDK\7600.16385.1`.
[Microsoft WDK 7.1 download](https://www.microsoft.com/en-us/download/details.aspx?id=11800)

The Win32 and x64 release libffi libraries are compiled without MSVC
whole-program optimization so they do not carry compiler-version-specific
link-time code generation. Earlier source and project settings are retained
in comments for comparison. Git history contains the complete originals.

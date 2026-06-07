# Generación del instalador Windows

## Prerrequisitos

1. Rust instalado (cargo --version)
2. pdfium descargado (.\scripts\download_pdfium.ps1)
3. Inno Setup 6 instalado desde https://jrsoftware.org/isdl.php

## Pasos

En PowerShell desde la raíz del proyecto pdf_editor:

    cargo build --release
    & "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\setup.iss

El instalador se genera en installer\output\PDFEditor-0.2.0-Setup.exe

## Contenido del instalador

- pdf_editor.exe (binario principal)
- pdfium.dll (motor PDF, requerida)
- Acceso directo en escritorio (opcional)
- Entrada en "Agregar o quitar programas" para desinstalación limpia

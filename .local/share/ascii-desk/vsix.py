#!/usr/bin/env python3
"""vsix.py CARPETA SALIDA.vsix: junta una extensión propia en un archivo instalable con «code --install-extension»."""
import json,os,sys,zipfile
D,S=sys.argv[1].rstrip("/"),sys.argv[2]; p=json.load(open(D+"/package.json"))
M=f'''<?xml version="1.0" encoding="utf-8"?><PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011"><Metadata><Identity Language="en-US" Id="{p["name"]}" Version="{p["version"]}" Publisher="{p["publisher"]}"/><DisplayName>{p["displayName"]}</DisplayName><Description>{p["description"]}</Description></Metadata><Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation><Dependencies/><Assets><Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/></Assets></PackageManifest>'''
C='<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="json" ContentType="application/json"/><Default Extension="js" ContentType="application/javascript"/><Default Extension="css" ContentType="text/css"/><Default Extension="vsixmanifest" ContentType="text/xml"/></Types>'
with zipfile.ZipFile(S,"w",zipfile.ZIP_DEFLATED) as z:
    z.writestr("[Content_Types].xml",C); z.writestr("extension.vsixmanifest",M)
    for r,_,F in os.walk(D):
        for f in sorted(F):
            if not f.startswith("."): z.write(f"{r}/{f}","extension/"+os.path.relpath(f"{r}/{f}",D))

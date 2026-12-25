import os, re
base=os.path.expanduser(r'~\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\webview2-com-sys-0.39.1\src\bindings.rs')
s=open(base,encoding='utf-8').read()
for pat in ['COREWEBVIEW2_PERMISSION_KIND_', 'COREWEBVIEW2_PERMISSION_STATE_', 'COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_', 'COREWEBVIEW2_WEB_ERROR_STATUS_']:
    vals=re.findall(r'pub const ('+pat+r'[A-Z0-9_]+): [^=]+=\s*([^;]+);', s)
    print(pat,len(vals))
    for k,v in vals: print('  ',k,'=',' '.join(v.split()))

s=open(r'crates/aero-win/src/win_app.rs',encoding='utf-8').read()
print('\n--- win_app lines ---')
for pat in ['update_config','UpdateConfig','WM_SETTINGCHANGE','ThemeChanged','system_prefers_dark','confirm_external','ConfirmExternal','window.set_title']:
    for m in re.finditer(re.escape(pat), s):
        line=s[:m.start()].count('\n')+1
        print(pat, line, s.split('\n')[line-1].strip()[:130])
print('\nWindowEvent matches:')
for m in re.finditer(r'WindowEvent::(\w+)', s):
    print(s[:m.start()].count('\n')+1, m.group(1))

// Tema indipendente dal caricamento delle misure; fallimento localStorage non blocca il sito.
export function initTheme({document,onChange=()=>{},storage}) {
  const root=document.documentElement;
  const dark=document.getElementById('darkTheme');
  const light=document.getElementById('lightTheme');
  const meta=document.querySelector('meta[name="theme-color"]');
  const apply=(theme,persist=false)=>{
    const selected=theme==='light'?'light':'dark';
    root.dataset.theme=selected;
    dark.setAttribute('aria-pressed',String(selected==='dark'));
    light.setAttribute('aria-pressed',String(selected==='light'));
    if(meta)meta.setAttribute('content',selected==='light'?'#ffffff':'#0a1018');
    if(persist)try{(storage??globalThis.localStorage)?.setItem('echo-theme',selected);}catch{}
    onChange(selected);
  };
  let saved;try{saved=(storage??globalThis.localStorage)?.getItem('echo-theme');}catch{}
  apply(saved==='light'||saved==='dark'?saved:root.dataset.theme);
  dark.addEventListener('click',()=>apply('dark',true));
  light.addEventListener('click',()=>apply('light',true));
  return apply;
}

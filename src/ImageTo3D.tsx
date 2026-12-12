import { useEffect, useState } from 'react';
import { Image } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

type JobResponse = { Response?: Record<string, any> };
export function ImageTo3D({ onNotice }: { onNotice: (message: string) => void }) {
  const [secretId,setSecretId]=useState('');
  const [secretKey,setSecretKey]=useState('');
  const [configured,setConfigured]=useState(false);
  const [credentialError,setCredentialError]=useState('');
  const [file,setFile]=useState<File|null>(null);
  const [format,setFormat]=useState('GLB');
  const [pbr,setPbr]=useState(true);
  const [jobId,setJobId]=useState('');
  const [result,setResult]=useState<JobResponse|null>(null);
  const [busy,setBusy]=useState(false);
  const [message,setMessage]=useState('Connect your Tencent Cloud credentials to begin.');
  useEffect(()=>{void invoke<boolean>('hunyuan_credential_status').then(setConfigured).catch(()=>setConfigured(false))},[]);
  async function saveCredentials(){
    setBusy(true);
    try{
      await invoke('hunyuan_save_credentials',{secretId,secretKey});
      const verified=await invoke<boolean>('hunyuan_credential_status');
      if(!verified) throw new Error('Windows Credential Manager did not return both saved credentials. Please try saving again.');
      setConfigured(true);setCredentialError('');setSecretId('');setSecretKey('');
      setMessage('Credentials saved and verified in Windows Credential Manager.');
      onNotice('Tencent Hunyuan3D credentials saved and verified securely.');
    }
    catch(e){const detail=String(e);setConfigured(false);setCredentialError(detail);setMessage('Credential save failed. See the message beside the Save button.');onNotice('Tencent credential save/verification failed.')}
    finally{setBusy(false)}
  }
  async function generate(){
    if(!file) {setMessage('Choose a JPG, PNG, or WEBP reference image.');return}
    if(file.size>4.5*1024*1024){setMessage('Image must be 4.5 MB or smaller.');return}
    setBusy(true);setResult(null);setJobId('');
    try{
      const dataUrl=await new Promise<string>((resolve,reject)=>{const reader=new FileReader();reader.onload=()=>resolve(String(reader.result));reader.onerror=()=>reject(new Error('Could not read image'));reader.readAsDataURL(file)});
      const imageBase64=dataUrl.split(',')[1];
      const response=await invoke<JobResponse>('hunyuan_submit_image',{imageBase64,resultFormat:format,enablePbr:pbr});
      const id=response.Response?.JobId;
      if(!id)throw new Error(JSON.stringify(response));
      setJobId(String(id));setResult(response);setMessage('Generation submitted. Tencent task ID: '+id);onNotice('Hunyuan3D generation submitted.');
    }catch(e){const detail=String(e);setMessage('Request failed: '+detail);onNotice('Hunyuan3D request failed: '+detail)}
    finally{setBusy(false)}
  }
  async function checkJob(){
    if(!jobId)return;
    setBusy(true);
    try{const response=await invoke<JobResponse>('hunyuan_query_job',{jobId});setResult(response);const r=response.Response||{};setMessage('Task status: '+(r.Status||r.JobStatus||'Response received')+(r.Progress!==undefined?' · '+r.Progress+'%':''));}
    catch(e){setMessage(String(e))}
    finally{setBusy(false)}
  }
  const response=result?.Response||{};
  const files=(response.ResultFile3Ds||response.ResultFile3D||[]) as Array<{Type?:string;Url?:string}>;
  return <div className="content-page">
    <div className="page-head"><div><div className="eyebrow">AI GENERATION · TENCENT CLOUD</div><h1>Image to 3D</h1><p>Generate a textured 3D asset from a single reference image using Hunyuan3D Rapid.</p></div></div>
    <div className="two-col">
      <section className="panel-card"><h3>Tencent Cloud credentials</h3>
        <p className="muted">SecretId and SecretKey are stored in Windows Credential Manager. They are never saved in browser storage or sent to the CharaStudio frontend after saving.</p>
        <div className="detail-row"><span>Credential status</span><b>{configured?'Connected locally':'Not configured'}</b></div>
        <label className="field-label">SecretId</label><input value={secretId} onChange={e=>setSecretId(e.target.value)} placeholder="Tencent Cloud SecretId" autoComplete="off"/>
        <label className="field-label">SecretKey</label><input type="password" value={secretKey} onChange={e=>setSecretKey(e.target.value)} placeholder="Tencent Cloud SecretKey" autoComplete="new-password"/>
        <button className="btn primary" disabled={busy||!secretId.trim()||!secretKey.trim()} onClick={()=>void saveCredentials()}>Save credentials securely</button>
        {credentialError&&<div role="alert" className="credential-error" style={{marginTop:12,padding:12,border:'1px solid #d66',borderRadius:8,whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}><b>Credential save error</b><p>{credentialError}</p></div>}
        {!credentialError&&configured&&<p role="status" className="muted">Credentials saved and verified locally.</p>}
        <p className="muted">Your Tencent account must have Hunyuan 3D service activated and the required API permissions.</p>
      </section>
      <section className="panel-card"><h3>Generate a 3D model</h3>
        <label className="field-label">Reference image · JPG / PNG / WEBP · up to 4.5 MB</label>
        <label className="upload-box"><Image size={22}/><b>{file?.name||'Choose reference image'}</b><small>{file?Math.round(file.size/1024)+' KB':'Single character or object, preferably clear front view'}</small><input type="file" accept="image/png,image/jpeg,image/webp" onChange={e=>setFile(e.target.files?.[0]||null)}/></label>
        <label className="field-label">Output format</label><select value={format} onChange={e=>setFormat(e.target.value)}><option>GLB</option><option>FBX</option><option>OBJ</option><option>STL</option><option>USDZ</option></select>
        <label className="toggle-row"><span>Enable PBR textures</span><input type="checkbox" checked={pbr} onChange={e=>setPbr(e.target.checked)}/></label>
        <button className="btn primary full" disabled={busy||!configured||!file} onClick={()=>void generate()}>{busy?'Please wait…':'Generate 3D model'}</button>
        <p className="muted">Generation is a paid cloud operation and may consume Tencent credits. The Rapid API allows one concurrent task by default.</p>
      </section>
      <section className="panel-card"><h3>Generation task</h3><div className="detail-row"><span>Job ID</span><b>{jobId||'No active task'}</b></div><p className="muted">{message}</p><button className="btn outline" disabled={busy||!jobId} onClick={()=>void checkJob()}>Check generation status</button></section>
      <section className="panel-card"><h3>Generated files</h3>{files.length?files.map((f,i)=><div className="detail-row" key={i}><span>{f.Type||'3D asset'}</span>{f.Url?<a href={f.Url} target="_blank" rel="noreferrer">Download result</a>:<b>Unavailable</b>}</div>):<p className="muted">Completed model download links will appear here after you check the task status. Tencent result links are temporary; download them promptly.</p>}</section>
    </div>
  </div>;
}

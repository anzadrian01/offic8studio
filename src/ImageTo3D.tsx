import { useEffect, useState } from 'react';
import { Image, Cpu, Cloud, RefreshCw, Download, CheckCircle2, AlertTriangle } from 'lucide-react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';

type JobResponse = { Response?: Record<string, any> };
const MODELADO_RELEASE = 'https://github.com/alegauss/modelado/releases/latest';

async function fileToBase64(file: File): Promise<string> {
  return await new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(',')[1] || '');
    reader.onerror = () => reject(new Error('Could not read the reference image.'));
    reader.readAsDataURL(file);
  });
}

export function ImageTo3D({ onNotice, onImport }: { onNotice: (message: string) => void; onImport: (file: File) => void }) {
  const [enginePath, setEnginePath] = useState('');
  const [modlyReady, setModlyReady] = useState(false);
  const [modlyModel, setModlyModel] = useState('hunyuan3d-mini');
  const [modlyBusy, setModlyBusy] = useState(false);
  const [modlyLaunching, setModlyLaunching] = useState(false);
  const [modlyMessage, setModlyMessage] = useState('Optional local Modly service is not connected.');
  const [engineError, setEngineError] = useState('');
  const [provider, setProvider] = useState('auto');
  const [file, setFile] = useState<File | null>(null);
  const [localBusy, setLocalBusy] = useState(false);
  const [localMessage, setLocalMessage] = useState('Checking for the local image-to-3D engine…');
  const [localOutput, setLocalOutput] = useState('');
  const [secretId,setSecretId]=useState('');
  const [secretKey,setSecretKey]=useState('');
  const [configured,setConfigured]=useState(false);
  const [credentialError,setCredentialError]=useState('');
  const [format,setFormat]=useState('GLB');
  const [pbr,setPbr]=useState(true);
  const [jobId,setJobId]=useState('');
  const [result,setResult]=useState<JobResponse|null>(null);
  const [cloudBusy,setCloudBusy]=useState(false);
  const [cloudMessage,setCloudMessage]=useState('Optional paid cloud generation is disconnected.');
  const [cloudOpen,setCloudOpen]=useState(false);

  async function detectEngine() {
    try {
      const path = await invoke<string>('local3d_engine_status');
      setEnginePath(path); setEngineError('');
      setLocalMessage('Local engine detected. Your reference image stays on this PC.');
    } catch (e) { setEnginePath(''); setEngineError(String(e)); setLocalMessage('Install the free local engine, then refresh detection.'); }
  }
  async function detectModly() {
    try {
      const message = await invoke<string>('modly_status');
      setModlyReady(true);
      setModlyMessage(message);
    } catch (e) {
      setModlyReady(false);
      setModlyMessage(String(e));
    }
  }

  async function launchModly() {
    setModlyLaunching(true);
    try { const message = await invoke<string>('modly_start'); setModlyMessage(message); await detectModly(); }
    catch (e) { setModlyMessage(String(e)); }
    finally { setModlyLaunching(false); }
  }

  async function generateWithModly() {
    if (!file) { setModlyMessage('Choose a full-body character reference image first.'); return; }
    if (file.size > 15 * 1024 * 1024) { setModlyMessage('Image must be 15 MB or smaller.'); return; }
    setModlyBusy(true);
    setModlyMessage('Submitting character reference to your local Modly service…');
    try {
      const imageBase64 = await fileToBase64(file);
      setModlyMessage('Generating locally in Modly. This can take several minutes; keep both apps open.');
      const outputPath = await invoke<string>('modly_generate', { imageBase64, imageMime: file.type, modelId: modlyModel });
      const response = await fetch(convertFileSrc(outputPath));
      if (!response.ok) throw new Error('Modly generated the GLB, but OFFIC8 Studio could not load it.');
      const blob = await response.blob();
      const generated = new File([blob], outputPath.split(/[\\/]/).pop() || 'Mixamo-Character.glb', { type: 'model/gltf-binary' });
      onImport(generated);
      setModlyMessage('Generated GLB imported. It is an unrigged mesh; use the Mixamo auto-rigger after checking its pose and silhouette.');
      onNotice('Modly character generation completed and imported.');
    } catch (e) {
      setModlyMessage('Modly generation failed: ' + String(e));
      onNotice('Modly generation failed: ' + String(e));
    } finally { setModlyBusy(false); }
  }

  useEffect(() => {
    void detectModly();
    void detectEngine();
    void invoke<boolean>('hunyuan_credential_status').then(setConfigured).catch(()=>setConfigured(false));
  }, []);

  async function generateLocal() {
    if (!file) { setLocalMessage('Choose a JPG, PNG, or WEBP reference image first.'); return; }
    if (file.size > 12 * 1024 * 1024) { setLocalMessage('Image must be 12 MB or smaller.'); return; }
    setLocalBusy(true); setLocalOutput(''); setLocalMessage('Preparing the image for local processing…');
    try {
      const imageBase64 = await fileToBase64(file);
      setLocalMessage('Generating locally. This may take a while on this PC; keep OFFIC8 Studio open.');
      const outputPath = await invoke<string>('local3d_generate', { imageBase64, imageMime: file.type, provider });
      setLocalOutput(outputPath);
      setLocalMessage('Local generation complete. Loading the GLB into the OFFIC8 Studio workspace…');
      const response = await fetch(convertFileSrc(outputPath));
      if (!response.ok) throw new Error('Generated GLB was saved, but OFFIC8 Studio could not read it for preview.');
      const blob = await response.blob();
      const generated = new File([blob], outputPath.split(/[\\/]/).pop() || 'Generated-Character.glb', { type: 'model/gltf-binary' });
      onImport(generated);
      setLocalMessage('Done — your generated GLB has been imported into the 3D workspace.');
      onNotice('Local image-to-3D generation completed and model imported.');
    } catch (e) {
      setLocalMessage('Local generation failed: ' + String(e));
      onNotice('Local image-to-3D generation failed: ' + String(e));
    } finally { setLocalBusy(false); }
  }

  async function saveCredentials(){
    setCloudBusy(true);
    try{
      await invoke('hunyuan_save_credentials',{secretId,secretKey});
      const verified=await invoke<boolean>('hunyuan_credential_status');
      if(!verified) throw new Error('Windows Credential Manager did not return both saved credentials.');
      setConfigured(true);setCredentialError('');setSecretId('');setSecretKey('');
      setCloudMessage('Tencent credentials saved and verified in Windows Credential Manager.');
      onNotice('Tencent Hunyuan3D credentials saved securely.');
    } catch(e) { const detail=String(e);setConfigured(false);setCredentialError(detail);setCloudMessage('Credential save failed.'); }
    finally { setCloudBusy(false); }
  }

  async function generateCloud(){
    if(!file){setCloudMessage('Choose a reference image first.');return}
    if(file.size>4.5*1024*1024){setCloudMessage('Tencent image must be 4.5 MB or smaller.');return}
    setCloudBusy(true);setResult(null);setJobId('');
    try{
      const imageBase64=await fileToBase64(file);
      const response=await invoke<JobResponse>('hunyuan_submit_image',{imageBase64,resultFormat:format,enablePbr:pbr});
      const id=response.Response?.JobId;
      if(!id)throw new Error(JSON.stringify(response));
      setJobId(String(id));setResult(response);setCloudMessage('Tencent generation submitted. Job ID: '+id);
    }catch(e){setCloudMessage('Cloud request failed: '+String(e))}
    finally{setCloudBusy(false)}
  }
  async function checkJob(){
    if(!jobId)return;
    setCloudBusy(true);
    try{const response=await invoke<JobResponse>('hunyuan_query_job',{jobId});setResult(response);const r=response.Response||{};setCloudMessage('Task status: '+(r.Status||r.JobStatus||'Response received')+(r.Progress!==undefined?' · '+r.Progress+'%':''));}
    catch(e){setCloudMessage(String(e))}
    finally{setCloudBusy(false)}
  }
  const response=result?.Response||{};
  const cloudFiles=(response.ResultFile3Ds||response.ResultFile3D||[]) as Array<{Type?:string;Url?:string}>;

  return <div className="content-page">
    <div className="page-head"><div><div className="eyebrow">LOCAL-FIRST · CHARACTER MESH GENERATION</div><h1>Image to 3D</h1><p>Generate a full-body character mesh locally, then prepare it for Mixamo auto-rigging. Paid cloud generation is optional.</p></div></div>
    <div className="two-col">
      <section className="panel-card">
        <h3><Cpu size={18}/> Local generation · Free</h3>
        <div className="detail-row"><span>Local engine</span><b>{enginePath?'Detected':'Not installed'}</b></div>
        {enginePath ? <p className="muted"><CheckCircle2 size={14}/> {enginePath}</p> : <div className="credential-error" style={{padding:12,borderRadius:8,whiteSpace:'pre-wrap'}}><AlertTriangle size={16}/> {engineError}</div>}
        <p className="muted">OFFIC8 Studio uses Modelado's local TripoSR pipeline through DirectML on compatible AMD GPUs, with CPU fallback. The first run downloads the model files (about 1 GB on the standard GPU path). Open Modelado once and accept its model licence terms if prompted. Your photo is processed locally.</p>
        <div className="detail-row"><span>Compute mode</span><b>Automatic (AMD GPU → CPU fallback)</b></div>
        <label className="field-label">Compute preference</label>
        <select value={provider} onChange={e=>setProvider(e.target.value)}>
          <option value="auto">Automatic · recommended</option>
          <option value="dml">DirectML · AMD GPU</option>
          <option value="cpu">CPU only · slower fallback</option>
        </select>
        <div style={{display:'flex',gap:8,flexWrap:'wrap',marginTop:12}}>
          <button className="btn outline" onClick={()=>void detectEngine()}><RefreshCw size={14}/> Refresh engine detection</button>
          <a className="btn outline" href="https://apps.microsoft.com/detail/9pb86ww5nrr2" target="_blank" rel="noreferrer">Install from Microsoft Store</a><a className="btn outline" href={MODELADO_RELEASE} target="_blank" rel="noreferrer">GitHub release</a>
        </div>
      </section>
      <section className="panel-card">
        <h3>Reference image</h3>
        <label className="field-label">JPG / PNG / WEBP · up to 12 MB</label>
        <label className="upload-box"><Image size={22}/><b>{file?.name||'Choose reference image'}</b><small>{file?Math.round(file.size/1024)+' KB':'Full-body character, front view, A-pose or T-pose, plain background'}</small><input type="file" accept="image/png,image/jpeg,image/webp" onChange={e=>setFile(e.target.files?.[0]||null)}/></label>
        <button className="btn primary full" disabled={localBusy||!enginePath||!file} onClick={()=>void generateLocal()}>{localBusy?'Generating locally…':'Generate locally · Free'}</button>
        <p className="muted">Output: GLB. A single image cannot reveal hidden sides, so the model's back and unseen details are AI-estimated.</p>
      </section>
      <section className="panel-card">
        <h3>Local generation status</h3>
        <p className="muted">{localMessage}</p>
        {localOutput&&<div className="detail-row"><span>Saved GLB</span><b>{localOutput}</b></div>}
      </section>
      <section className="panel-card">
        <h3><Cpu size={18}/> Character generation · Modly local</h3>
        <div className="detail-row"><span>Modly service</span><b>{modlyReady ? 'Connected' : 'Not running'}</b></div>
        <p className="muted">{modlyMessage}</p>
        <label className="field-label">Modly model ID</label>
        <input value={modlyModel} onChange={e=>setModlyModel(e.target.value)} placeholder="hunyuan3d-mini"/>
        <div style={{display:'flex',gap:8,flexWrap:'wrap',marginTop:10}}>
          <button className="btn outline" disabled={modlyLaunching} onClick={()=>void launchModly()}><RefreshCw size={14}/> {modlyLaunching ? "Starting Modly…" : "Launch / connect Modly"}</button>
          <button className="btn outline" onClick={()=>void detectModly()}>Refresh status</button>
          <a className="btn outline" href="https://github.com/lightningpixel/modly/releases/latest" target="_blank" rel="noreferrer">Get Modly</a>
        </div>
        <button className="btn primary full" style={{marginTop:12}} disabled={!modlyReady||modlyBusy||!file||!modlyModel.trim()} onClick={()=>void generateWithModly()}>
          {modlyBusy ? 'Generating character locally…' : 'Generate character with Modly'}
        </button>
        <p className="muted">Modly must be installed on this PC; OFFIC8 Studio can launch it and connect to its local API. No image is sent to a cloud service by this local bridge. The RX 580 may not be supported by Modly's current AMD GPU path, so CPU fallback depends on the selected model and may be very slow.</p>
      </section>
      <section className="panel-card">
        <h3><CheckCircle2 size={18}/> Mixamo preparation</h3>
        <p className="muted">For the best auto-rig result, use a single full-body front view in a neutral A-pose or T-pose, with both arms and legs clearly separated from the torso, hands and feet visible, and a plain background. Avoid props, capes, crossed limbs, and cropped joints.</p>
        <div className="detail-row"><span>Generation output</span><b>Unrigged GLB mesh</b></div>
        <div className="detail-row"><span>Next step</span><b>Blender FBX → Mixamo Auto-Rigger</b></div>
        <p className="muted">Image-to-3D cannot guarantee a Mixamo-compatible mesh. Check for fused limbs, missing fingers, holes, and hidden geometry before uploading. Mixamo performs the skeleton creation; OFFIC8 Studio's FBX export only converts the mesh and does not rig it.</p>
      </section>
      <section className="panel-card">
        <h3><Cloud size={18}/> Optional paid cloud provider</h3>
        <p className="muted">Tencent Hunyuan3D is optional and may charge per generation. You do not need Tencent credentials to use local generation.</p>
        <button className="btn outline" onClick={()=>setCloudOpen(v=>!v)}>{cloudOpen?'Hide Tencent settings':'Configure Tencent Hunyuan3D'}</button>
        {cloudOpen&&<>
          <div className="detail-row"><span>Credential status</span><b>{configured?'Connected locally':'Not configured'}</b></div>
          <label className="field-label">SecretId</label><input value={secretId} onChange={e=>setSecretId(e.target.value)} placeholder="Tencent Cloud SecretId" autoComplete="off"/>
          <label className="field-label">SecretKey</label><input type="password" value={secretKey} onChange={e=>setSecretKey(e.target.value)} placeholder="Tencent Cloud SecretKey" autoComplete="new-password"/>
          <button className="btn outline" disabled={cloudBusy||!secretId.trim()||!secretKey.trim()} onClick={()=>void saveCredentials()}>Save credentials securely</button>
          {credentialError&&<p role="alert" className="credential-error">{credentialError}</p>}
          <label className="field-label">Cloud output format</label><select value={format} onChange={e=>setFormat(e.target.value)}><option>GLB</option><option>FBX</option><option>OBJ</option><option>STL</option><option>USDZ</option></select>
          <label className="toggle-row"><span>Enable PBR textures</span><input type="checkbox" checked={pbr} onChange={e=>setPbr(e.target.checked)}/></label>
          <button className="btn outline full" disabled={cloudBusy||!configured||!file} onClick={()=>void generateCloud()}>{cloudBusy?'Please wait…':'Generate using paid Tencent API'}</button>
          <div className="detail-row"><span>Job ID</span><b>{jobId||'No active task'}</b></div>
          <p className="muted">{cloudMessage}</p>
          <button className="btn outline" disabled={cloudBusy||!jobId} onClick={()=>void checkJob()}>Check cloud task status</button>
          {cloudFiles.map((f,i)=><div className="detail-row" key={i}><span>{f.Type||'3D asset'}</span>{f.Url?<a href={f.Url} target="_blank" rel="noreferrer"><Download size={14}/> Download</a>:<b>Unavailable</b>}</div>)}
        </>}
      </section>
    </div>
  </div>;
}

#!/usr/bin/env python3
"""VRM/glTF census + extraction for the Vesper Isles character study.

Stdlib only. Run ON PRIMO against the located .vrm file(s):

    python3 vrm_census.py <file.vrm> [--extract-dir DIR] [--out census.json]

Mechanical counts only: meshes/primitives, verts/faces, morph targets,
VRM blendshape groups (VRM 0.x `blendShapeMaster` and VRM 1.0
`expressions`), humanoid bone map, skins/joints, skinning influence
distribution + Shannon entropy (DISPOSE shape), VRMC_springBone chains /
colliders / parameters (1.0) and VRM 0.x secondaryAnimation, materials
incl. MToon (VRMC_materials_mtoon / materialProperties shader VRM/MToon),
images (extracted byte-identical when --extract-dir is given; pixel
decode is reported as a separate step, not done here).

Verifier: prints GLB byte-consumption (JSON chunk + BIN chunk lengths
vs file size) and the file sha256; a second reader (estate
vrm_inspect/vrm_grade in lumen, or Blender glTF import census) must
agree on verts/faces/morphs before any number is cited as PASS.

Fold note (2026-12-04): folded into wannier as `cells/vrm-census`
from the study instrument of record (pre-fold source sha256
bc9d83c64b2f819c79a806e0734cc2c3220bc9b0aa8c919791dd61cfe582d5d9).
The census logic is unchanged; the fold adds fail-closed GLB
framing validation — a truncated or corrupt GLB exits with a named
`vrm_census: error: ...` message and exit code 2, never a traceback
and never a silent partial census.
"""
import argparse, hashlib, json, math, struct, sys
from collections import Counter, defaultdict

CT = {5120: ('b',1),5121:('B',1),5122:('h',2),5123:('H',2),5125:('I',4),5126:('f',4)}
NC = {'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}

class CensusError(Exception):
    """A named, fail-closed census failure (no partial output)."""

def read_glb(path):
    try:
        data = open(path,'rb').read()
    except OSError as e:
        raise CensusError(f'cannot read {path}: {e.strerror or e}')
    sha = hashlib.sha256(data).hexdigest()
    if len(data) < 12:
        raise CensusError(f'truncated GLB: file is {len(data)} bytes, the GLB header alone is 12')
    if data[:4] != b'glTF':
        raise CensusError("not a GLB: missing 'glTF' magic")
    ver, total = struct.unpack_from('<II', data, 4)
    if ver != 2:
        raise CensusError(f'unsupported GLB version {ver} (expected 2)')
    if total != len(data):
        raise CensusError(f'truncated/corrupt GLB: header declares {total} bytes, file has {len(data)}')
    off=12; js=None; binchunk=None
    while off < total:
        if off+8 > total:
            raise CensusError('truncated GLB: chunk header runs past end of file')
        clen, ctype = struct.unpack_from('<II', data, off); off+=8
        if off+clen > total:
            raise CensusError(f'truncated GLB: chunk at offset {off-8} declares {clen} bytes, only {total-off} remain')
        chunk = data[off:off+clen]; off+=clen
        if ctype==0x4E4F534A:
            try: js=json.loads(chunk)
            except ValueError as e: raise CensusError(f'corrupt GLB: JSON chunk is not valid JSON ({e})')
        elif ctype==0x004E4942: binchunk=chunk
    if js is None:
        raise CensusError('corrupt GLB: no JSON chunk')
    return data, sha, js, binchunk, off

def accessor(gltf, binchunk, idx):
    a=gltf['accessors'][idx]; bv=gltf['bufferViews'][a['bufferView']]
    off=bv.get('byteOffset',0)+a.get('byteOffset',0)
    fmt,sz = CT[a['componentType']]; n=NC[a['type']]
    stride = bv.get('byteStride', sz*n)
    out=[]
    for i in range(a['count']):
        out.append(struct.unpack_from('<'+fmt*n, binchunk, off+i*stride))
    return out

def entropy(counter, total):
    return -sum((c/total)*math.log2(c/total) for c in counter.values() if c)

def census():
    ap=argparse.ArgumentParser(); ap.add_argument('vrm')
    ap.add_argument('--extract-dir'); ap.add_argument('--out')
    args=ap.parse_args()
    data, sha, g, binchunk, consumed = read_glb(args.vrm)
    r={'file':args.vrm,'bytes':len(data),'sha256':sha,
       'glb_consumed_bytes':consumed,
       'asset':g.get('asset'), 'extensionsUsed':g.get('extensionsUsed',[])}
    # meshes / morphs
    meshes=[]; tot_v=tot_f=0; morph_names=[]
    for m in g.get('meshes',[]):
        prims=[]
        for p in m.get('primitives',[]):
            av=g['accessors'][p['attributes']['POSITION']]['count']; tot_v+=av
            f=0
            if 'indices' in p: f=g['accessors'][p['indices']]['count']//3; tot_f+=f
            tg=[t.get('name') for t in p.get('targets',[])]
            morph_names += [t for t in tg if t]
            prims.append({'verts':av,'faces':f,'material':p.get('material'),
                          'targets':tg,'extras_targetNames':(p.get('extras') or {}).get('targetNames')})
        meshes.append({'name':m.get('name'),'primitives':prims,
                       'extras_targetNames':(m.get('extras') or {}).get('targetNames')})
    r['meshes']=meshes; r['total_verts']=tot_v; r['total_faces']=tot_f
    r['morph_target_names_flat']=morph_names
    # skins + influence distribution / entropy (DISPOSE shape)
    skins=[]
    for s in g.get('skins',[]):
        skins.append({'name':s.get('name'),'joints':len(s.get('joints',[])),
                      'skeleton':s.get('skeleton')})
    r['skins']=skins
    r['nodes']=[{'name':n.get('name'),'mesh':n.get('mesh'),'skin':n.get('skin')} for n in g.get('nodes',[])]
    infl=Counter(); wsum=Counter()
    for m in g.get('meshes',[]):
        for p in m.get('primitives',[]):
            if 'JOINTS_0' not in p['attributes'] or 'WEIGHTS_0' not in p['attributes']: continue
            W=accessor(g,binchunk,p['attributes']['WEIGHTS_0'])
            for w in W:
                k=sum(1 for x in w if x>1e-6); infl[k]+=1
                for x in w:
                    if x>1e-6: wsum[round(x,2)]+=1
            tot=sum(infl.values())
    if infl:
        tot=sum(infl.values())
        r['skinning']={'verts_sampled':tot,'influence_count_hist':dict(sorted(infl.items())),
                       'entropy_bits':round(entropy(wsum, sum(wsum.values())),4),
                       'weight_value_hist_top':wsum.most_common(20)}
    # materials / MToon
    mats=[]
    for mt in g.get('materials',[]):
        ext=mt.get('extensions',{})
        mats.append({'name':mt.get('name'),'pbr':mt.get('pbrMetallicRoughness'),
                     'mtoon_VRMC':ext.get('VRMC_materials_mtoon'),
                     'mtoon_KHR':ext.get('KHR_materials_unlit')})
    r['materials']=mats
    r['textures']=g.get('textures',[]); r['images']=[{'name':im.get('name'),'mimeType':im.get('mimeType'),'bufferView':im.get('bufferView')} for im in g.get('images',[])]
    r['animations']=[{'name':a.get('name'),'channels':len(a.get('channels',[])),'samplers':len(a.get('samplers',[]))} for a in g.get('animations',[])]
    # VRM extensions: 1.0 VRMC_vrm, 0.x VRM
    ext=g.get('extensions',{})
    vrmc=ext.get('VRMC_vrm'); vrm0=ext.get('VRM')
    r['vrm']={}
    if vrmc:
        r['vrm']['specVersion']=vrmc.get('specVersion'); r['vrm']['meta']=vrmc.get('meta')
        r['vrm']['humanoid']=(vrmc.get('humanoid') or {}).get('humanBones')
        ex=vrmc.get('expressions') or {}
        r['vrm']['expressions']={k:{'binds':len(v.get('morphTargetBinds',[])),
            'materialColorBinds':len(v.get('materialColorBinds',[])),
            'isBinary':v.get('isBinary')} for k,v in
            list((ex.get('preset') or {}).items())+list((ex.get('custom') or {}).items())}
        r['vrm']['lookAt']=vrmc.get('lookAt'); r['vrm']['firstPerson']=vrmc.get('firstPerson')
    if vrm0:
        r['vrm']['vrm0_exporterVersion']=vrm0.get('exporterVersion')
        r['vrm']['vrm0_meta']=vrm0.get('meta')
        r['vrm']['vrm0_humanoid']=[{'bone':h.get('bone'),'node':h.get('node')} for h in vrm0.get('humanoid',{}).get('humanBones',[])]
        bsm=vrm0.get('blendShapeMaster') or {}
        r['vrm']['vrm0_blendShapeGroups']=[{'name':gr.get('name'),'presetName':gr.get('presetName'),
            'binds':len(gr.get('binds',[])),'isBinary':gr.get('isBinary'),
            'materialValues':len(gr.get('materialValues',[]))} for gr in bsm.get('blendShapeGroups',[])]
        r['vrm']['vrm0_secondaryAnimation']=vrm0.get('secondaryAnimation')
        r['vrm']['vrm0_materialProperties']=[{'name':mp.get('name'),'shader':mp.get('shader'),
            'floatProperties':mp.get('floatProperties'),'vectorProperties':mp.get('vectorProperties')} for mp in vrm0.get('materialProperties',[])]
    sb=(ext.get('VRMC_springBone') or {})
    if sb: r['vrm']['springBone']={'springs':sb.get('springs'),'colliders':sb.get('colliders'),'colliderGroups':sb.get('colliderGroups')}
    if args.extract_dir:
        import os; os.makedirs(args.extract_dir, exist_ok=True)
        for i,im in enumerate(g.get('images',[])):
            if 'bufferView' not in im: continue
            bv=g['bufferViews'][im['bufferView']]
            raw=binchunk[bv.get('byteOffset',0):bv.get('byteOffset',0)+bv['byteLength']]
            extn='.png' if im.get('mimeType')=='image/png' else '.jpg'
            fn=os.path.join(args.extract_dir, f'image_{i:02d}{extn}')
            open(fn,'wb').write(raw)
            print('extracted', fn, len(raw), hashlib.sha256(raw).hexdigest())
        json.dump(g, open(os.path.join(args.extract_dir,'gltf.json'),'w'), indent=1)
    out=json.dumps(r, indent=1, default=str)
    print(out)
    if args.out: open(args.out,'w').write(out)

def main():
    try:
        census()
    except CensusError as e:
        print(f'vrm_census: error: {e}', file=sys.stderr); return 2
    except Exception as e:  # malformed structure below the framing layer
        print(f'vrm_census: error: malformed GLB/VRM ({type(e).__name__}: {e})', file=sys.stderr); return 2
    return 0

if __name__=='__main__': sys.exit(main())

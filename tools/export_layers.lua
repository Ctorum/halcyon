-- Exporta as camadas dos sprites aprovados para tools/.layers (usado por art_actions.py).
local ROOT=app.fs.filePath(app.fs.filePath(debug.getinfo(1,'S').source:sub(2)))
local OUT=app.fs.joinPath(ROOT,'tools','.layers')
app.fs.makeAllDirectories(OUT)
local DIRS={'S','SE','E','NE','N'}
local function save(spr,f,layer,path)
  local img=Image(64,64)
  local cel=layer:cel(f) if cel then img:drawImage(cel.image,cel.position) end
  img:saveAs(app.fs.joinPath(OUT,path))
end
for _,name in ipairs{'heroina','heroi'} do
  local base=app.open(app.fs.joinPath(ROOT,'assets','characters',name..'.aseprite'))
  for d,dir in ipairs(DIRS) do for _,l in ipairs(base.layers) do save(base,d,l,name..'_'..dir..'_'..l.name..'.png') end end
  base:close()
  local anim=app.open(app.fs.joinPath(ROOT,'assets','characters',name..'_anim.aseprite'))
  for _,t in ipairs(anim.tags) do
    local kind,dir=t.name:match('(%a+)_(%a+)')
    if kind=='run' then
      local f=t.fromFrame.frameNumber+1   -- quadro de passada aberta
      for _,l in ipairs(anim.layers) do save(anim,f,l,name..'_'..dir..'_stride_'..l.name..'.png') end
    end
  end
  -- só a katana de cada quadro do anim, na mesma grade do _sheet.png (para o brilho)
  local glow=Image(256,640)
  for row,t in ipairs(anim.tags) do
    for f=t.fromFrame.frameNumber,t.toFrame.frameNumber do
      for _,l in ipairs(anim.layers) do if l.name=='katana' then
        local cel=l:cel(f) if cel then glow:drawImage(cel.image,Point((f-t.fromFrame.frameNumber)*64+cel.position.x,(row-1)*64+cel.position.y)) end
      end end
    end
  end
  glow:saveAs(app.fs.joinPath(OUT,name..'_sheet_katana.png'))
  anim:close()
end
print('ok')

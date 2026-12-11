-- Gera os .aseprite (fonte editável) a partir das folhas PNG geradas pelos scripts art_*.py.
-- Atenção: sobrescreve os .aseprite destes arquivos; não toca nos sprites dos personagens base/anim.
local ROOT=app.fs.filePath(app.fs.filePath(debug.getinfo(1,'S').source:sub(2)))
local function path(p) return app.fs.joinPath(ROOT,'assets',p) end
local function strip(name,w,tags)           -- tira horizontal ou grade -> um quadro por célula
  local img=Image{fromFile=path(name..'.png')}
  local h=img.height
  local rows=1
  if tags then h=64 rows=img.height//64 end
  local cols=img.width//w
  local spr=Sprite(w,h)
  local n=0
  for r=0,rows-1 do for c=0,cols-1 do
    n=n+1
    if n>1 then spr:newEmptyFrame(n) end
    local cell=Image(w,h) cell:drawImage(img,Point(-c*w,-r*h))
    spr:newCel(spr.layers[1],n,cell,Point(0,0))
    spr.frames[n].duration=0.08
  end end
  if tags then
    for r,dir in ipairs{'S','SE','E','NE','N'} do
      for _,t in ipairs(tags) do local g=spr:newTag((r-1)*cols+t[2],(r-1)*cols+t[3]) g.name=t[1]..'_'..dir end
    end
  end
  spr:saveAs(path(name..'.aseprite')) spr:close()
end
local ACT={{'kesa',1,5},{'gyaku',6,10},{'varrida',11,15},{'giro',16,20},{'corte_cima',21,25},{'estocada',26,30},{'dash',31,32},{'imbue',33,36},{'pillar',37,40},{'ascendente',41,45}}
for _,n in ipairs{'heroina','heroi'} do strip('characters/'..n..'_actions',64,ACT) end
for _,k in ipairs{'slash','slash_light'} do for i=1,7 do for _,d in ipairs{'S','SE','E','NE','N'} do strip('fx/'..k..i..'_'..d,72) end end end
strip('fx/sword_light',48) strip('fx/impact',32) strip('fx/impact_light',48) strip('fx/dust',32) strip('fx/aura',64) strip('fx/pillar',64)
strip('enemies/slime',32)
for _,n in ipairs{'tiles/terrain','tiles/temple','tiles/water','tiles/canopy'} do
  local img=Image{fromFile=path(n..'.png')} local spr=Sprite(img.width,img.height)
  spr.cels[1].image=img spr.gridBounds=Rectangle(0,0,16,16) spr:saveAs(path(n..'.aseprite')) spr:close()
end
for _,f in ipairs(app.fs.listFiles(path('tiles/props'))) do
  if f:match('%.png$') then local img=Image{fromFile=path('tiles/props/'..f)} local spr=Sprite(img.width,img.height)
    spr.cels[1].image=img spr:saveAs(path('tiles/props/'..f:gsub('%.png$','.aseprite'))) spr:close() end
end
print('ok')

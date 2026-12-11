local A='/home/kami/Documents/self/halcyon/assets/characters/'
local NAME=NAME or 'heroina'
local pc=app.pixelColor
local function hex(v) return pc.rgba((v>>16)&255,(v>>8)&255,v&255) end
local OUT=hex(0x1a1426)
local ORDER={'pernas','cabelo_tras','corpo','rosto','katana','cabelo_frente'}
local DIRS={{'S',0,1},{'SE',.7,.7},{'E',1,0},{'NE',.7,-.7},{'N',0,-1}}
local src=app.open(A..NAME..'.aseprite')
local base={}
for f=1,5 do base[f]={} for _,l in ipairs(src.layers) do local c=l:cel(f) if c then local img=Image(64,64) img:drawImage(c.image,c.position) base[f][l.name]=img end end end
src:close()

local function r(v) return math.floor(v+0.5) end
-- copy img, moving each pixel by fn(x,y) -> dx,dy ; pixels at y>=cut are dropped
local function warp(img,fn,cut)
  local o=Image(64,64)
  for y=0,63 do if not cut or y<cut then for x=0,63 do local c=img:getPixel(x,y) if pc.rgbaA(c)>0 then
    local dx,dy=fn(x,y) local nx,ny=x+dx,y+dy if nx>=0 and ny>=0 and nx<64 and ny<64 then o:drawPixel(nx,ny,c) end end end end end
  return o
end

-- ---- legs: hip -> knee -> ankle, then a boot ----
local function stamp(img,x,y,w,c) for j=0,w-1 do for i=0,w-1 do local px,py=r(x-w/2)+i,r(y-w/2)+j if px>=0 and py>=0 and px<64 and py<64 then img:drawPixel(px,py,c) end end end end
local function seg(img,x0,y0,x1,y1,w,c) local n=math.max(1,math.ceil(math.max(math.abs(x1-x0),math.abs(y1-y0))*2)) for i=0,n do local t=i/n stamp(img,x0+(x1-x0)*t,y0+(y1-y0)*t,w,c) end end
local function rows(img,x,y,w,h,c) for j=y,y+h-1 do for i=x,x+w-1 do if i>=0 and j>=0 and i<64 and j<64 then img:drawPixel(i,j,c) end end end end
local function leg(hipx,fx,fy,kx,ky,near,dx)
  local g=Image(64,64)
  local trouser,boot,light=hex(near and 0x3a4678 or 0x1d1f3f),hex(near and 0x8a5a48 or 0x54323a),hex(near and 0xb07a58 or 0x8a5a48)
  seg(g,hipx,44,kx,ky,4,trouser) seg(g,kx,ky,fx,fy,3,trouser)
  -- short boot that follows the shin, so the sole tilts with the leg
  local vx,vy=fx-kx,fy-ky local d=math.max(0.1,math.sqrt(vx*vx+vy*vy)) vx,vy=vx/d,vy/d
  seg(g,fx-vx*2.5,fy-vy*2.5,fx,fy,4,boot)
  local tx,ty=vy,-vx if tx*dx<0 then tx,ty=-tx,-ty end
  if math.abs(dx)>0 then seg(g,fx,fy,fx+tx*3,fy+ty*3,3,boot) end
  seg(g,fx-vx*3-tx,fy-vy*3-ty,fx-vx*3+tx,fy-vy*3+ty,1,hex(0xe0a64a))
  seg(g,fx-vx,fy-vy,fx-vx,fy-vy,1,light)
  local o=g:clone()
  for y=1,62 do for x=1,62 do if pc.rgbaA(g:getPixel(x,y))==0 then
    for _,q in ipairs{{1,0},{-1,0},{0,1},{0,-1}} do if pc.rgbaA(g:getPixel(x+q[1],y+q[2]))>0 then o:drawPixel(x,y,OUT) break end end end end end
  return o
end
-- scissor run. The boots are the idle pixels of each direction, only moved: same size and shape in every frame
-- 4-frame cycle: passing, stride A, passing, stride B (reference sent by the user)
local BOB={-1,0,-1,0}                                 -- body is 1 px higher when the legs pass
local function crop(img,x0,x1)
  local o=Image(64,64) local sum,n=0,0
  for y=53,59 do for x=x0,x1 do local c=img:getPixel(x,y) if pc.rgbaA(c)>0 then o:drawPixel(x,y,c) if y==53 then sum=sum+x n=n+1 end end end end
  return {img=o,cx=r(sum/math.max(1,n))}
end
local function darker(b)
  local o=b.img:clone()
  for y=53,59 do for x=0,63 do local c=o:getPixel(x,y) if pc.rgbaA(c)>0 and c~=OUT then
    o:drawPixel(x,y,pc.rgba(pc.rgbaR(c)*7//10,pc.rgbaG(c)*7//10,pc.rgbaB(c)*7//10)) end end end
  return {img=o,cx=b.cx}
end
-- {screen-left boot, screen-right boot}; side-on they overlap in idle, so both legs use the near one
local function boots(d,img)
  if d==1 or d==5 then return crop(img,18,31),crop(img,32,46) end
  if d==3 then local near=crop(img,26,35) return near,near end
  return crop(img,18,32),crop(img,33,46)
end
local function legs(d,dir,i,bob)
  local _,dx,dy=table.unpack(dir)
  local g=Image(64,64) local list={}
  local A1,B1=boots(d,base[d].corpo)
  local stride=(i%2==1)
  for k,side in ipairs{-1,1} do
    local b=k==1 and A1 or B1
    local lead=((i==1)==(k==1))                        -- this leg is forward in stride A, the other in B
    local swing=((i==2)==(k==1))                       -- this foot is the one in the air while passing
    local ox,oy,near=0,0,true
    local hipx
    if dx==1 then                                      -- side-on: reach along x
      local reach,lift=0,0
      if stride then reach=lead and 6 or -6 lift=lead and 0 or 1
      else reach=swing and -2 or 0 lift=swing and 3 or 0 end
      near=side>0 if not near then b=darker(b) end
      ox,oy,hipx=32+reach-b.cx,-lift,32+side
    else
      -- depth is read from height: the foot closer to the camera sits lower, the other higher and darker.
      -- each leg keeps its own side of the body, so they never cross
      hipx=32+side*3
      local right=k==2
      if stride then
        local closer=(lead==(dy>0))                    -- walking down the lead foot comes closer, walking up it leaves
        oy=closer and 2 or -3
        if not closer then b=darker(b) near=false end
        if dx~=0 then ox=lead and (right and 2 or 1) or (right and -1 or -2) end
      elseif swing then oy=-2 end
    end
    local depth=(near and 1 or 0)*10+oy
    local ax,ay=b.cx+ox,53+oy
    local one=Image(64,64)
    seg(one,hipx,45,ax,ay,dx==1 and 3 or 4,hex(near and 0x272c56 or 0x1d1f3f))
    local o=one:clone()
    for y=1,62 do for x=1,62 do if pc.rgbaA(one:getPixel(x,y))==0 then
      for _,p in ipairs{{1,0},{-1,0},{0,1},{0,-1}} do if pc.rgbaA(one:getPixel(x+p[1],y+p[2]))>0 then o:drawPixel(x,y,OUT) break end end end end end
    o:drawImage(b.img,Point(ox,oy))
    list[#list+1]={depth,o}
  end
  table.sort(list,function(a,b) return a[1]<b[1] end)
  for _,e in ipairs(list) do g:drawImage(e[2]) end
  return g
end

-- ---- arm swing: each arm shears from the shoulder, opposite to the legs ----
local MASK={ -- per direction: sword arm, wide sleeve (polygons round the idle arms)
  {{26,30, 28,33, 25,37, 23,45, 17,45, 17,41, 20,34, 22,31}, {36,30, 40,30, 45,37, 47,45, 45,47, 40,48, 38,45, 37,37}},
  {{25,30, 29,32, 27,37, 26,45, 21,45, 21,41, 23,34}, {36,30, 39,30, 43,37, 45,45, 42,48, 38,48, 36,38}},
  {{29,30, 34,31, 33,37, 32,46, 27,46, 27,42, 29,36}},
  {{35,30, 39,30, 41,34, 43,42, 43,47, 38,47, 38,41, 35,36}, {31,30, 27,30, 23,37, 21,45, 23,48, 28,48, 30,45, 30,37}},
  {{34,30, 38,30, 41,34, 43,42, 43,47, 38,47, 37,41, 34,36}, {29,30, 25,30, 21,37, 19,45, 21,48, 26,48, 28,45, 28,37}},
}
local FWD ={{0,2},{2,1},{4,-1},{2,-2},{0,-2}}          -- hand offset when that arm is in front
local BACK={{0,-3},{-2,-2},{-4,-1},{-2,1},{0,2}}
local TORSO={{27,36},{28,37},{29,34},{27,36},{27,36}}  -- columns still covered by the tunic once an arm leaves
local function inside(p,x,y)
  local c=false local n=#p
  local j=n-1
  for i=1,n,2 do
    local xi,yi,xj,yj=p[i],p[i+1],p[j],p[j+1]
    if (yi>y+.5)~=(yj>y+.5) and x+.5<(xj-xi)*(y+.5-yi)/(yj-yi)+xi then c=not c end
    j=i
  end
  return c
end
local function swing(d,i)
  local corpo=base[d].corpo:clone()
  if i%2==0 then return corpo,{0,0} end
  local swordFront=(i==1)==(d>=3)                      -- E, NE, N: sword arm leads on frame 1; S, SE: the sleeve
  local arms,hand={}, {0,0}
  for k,poly in ipairs(MASK[d]) do
    local arm=Image(64,64)
    for y=29,48 do for x=0,63 do local c=corpo:getPixel(x,y) if pc.rgbaA(c)>0 and inside(poly,x,y) then
      arm:drawPixel(x,y,c)
      local covered=x>=TORSO[d][1] and x<=TORSO[d][2]
      corpo:drawPixel(x,y,covered and hex(0x3a4678) or pc.rgba(0,0,0,0))
    end end end
    local front=(k==1)==swordFront
    arms[#arms+1]={arm,front and FWD[d] or BACK[d],front}
    if k==1 then hand=front and FWD[d] or BACK[d] end
  end
  for y=29,48 do for x=1,62 do if pc.rgbaA(corpo:getPixel(x,y))==0 then
    local l,rr=corpo:getPixel(x-1,y),corpo:getPixel(x+1,y)
    if l==hex(0x3a4678) or rr==hex(0x3a4678) then corpo:drawPixel(x,y,OUT) end end end end
  table.sort(arms,function(a,b) return (a[3] and 1 or 0)<(b[3] and 1 or 0) end)
  for _,a in ipairs(arms) do
    local img,off=a[1],a[2] local moved=Image(64,64) local last=0
    for y=29,48 do
      local t=math.max(0,math.min(1,(y-31)/12))
      local ox,oy=r(off[1]*t),r(off[2]*t)
      for x=0,63 do local c=img:getPixel(x,y) if pc.rgbaA(c)>0 then
        local nx=x+ox if nx>=0 and nx<64 then
          moved:drawPixel(nx,y+oy,c)
          if oy>last then moved:drawPixel(nx,y+oy-1,c) end   -- no gap where the arm stretches
        end end end
      last=oy
    end
    corpo:drawImage(moved)
  end
  -- drop crumbs of up to 3 px left behind by the cut
  local seen={}
  for y=0,63 do for x=0,63 do if not seen[y*64+x] and pc.rgbaA(corpo:getPixel(x,y))>0 then
    local group={{x,y}} seen[y*64+x]=true local k=1
    while group[k] do local gx,gy=group[k][1],group[k][2] k=k+1
      for ny=gy-1,gy+1 do for nx=gx-1,gx+1 do
        if nx>=0 and ny>=0 and nx<64 and ny<64 and not seen[ny*64+nx] and pc.rgbaA(corpo:getPixel(nx,ny))>0 then seen[ny*64+nx]=true group[#group+1]={nx,ny} end
      end end end
    if #group<=3 then for _,q in ipairs(group) do corpo:drawPixel(q[1],q[2],pc.rgba(0,0,0,0)) end end
  end end end
  return corpo,hand
end

local frames,tags={},{}
for d,dir in ipairs(DIRS) do                        -- idle: 4 frames, breathing and loose hair
  local first=#frames+1
  for i=0,3 do
    local breath=({0,0,1,1})[i+1] local sway=({0,1,0,-1})[i+1]
    local f={}
    for n,img in pairs(base[d]) do
      local hair=n:match('cabelo') and true
      if n=='corpo' then                            -- boots stay planted
        local o=warp(img,function() return 0,breath end,48)
        for y=48,63 do for x=0,63 do local c=img:getPixel(x,y) if pc.rgbaA(c)>0 then o:drawPixel(x,y,c) end end end
        f[n]=o
      else f[n]=warp(img,function(x,y) return (hair and y>=(NAME=="heroi" and 24 or 36)) and sway or 0,breath end) end
    end
    frames[#frames+1]={f,0.2}
  end
  tags[#tags+1]={'idle_'..dir[1],first,#frames}
end
for d,dir in ipairs(DIRS) do                        -- run: 8 frames
  local first=#frames+1 local _,dx,dy=table.unpack(dir)
  for i=0,3 do
    local p=i/4
    local bob=BOB[i+1]
    local f={pernas=legs(d,dir,i,bob)}
    local corpo,hand=swing(d,i)
    for n,img in pairs(base[d]) do
      if n=='corpo' then img=corpo end
      local hair=n:match('cabelo') and true
      f[n]=warp(img,function(x,y)
        local sx=r(dx*(y<38 and 2 or 1))             -- lean into the run
        if dx==0 and i%2==1 then sx=i==1 and -1 or 1 end
        local sy=bob
        if hair and y>22 then                        -- hair trails behind and ripples
          local t=math.min(1,(y-22)/22)
          sx=sx+r(-dx*5*t+math.sin(4*math.pi*p-y/5)*1.4*t)
          if y>30 then sy=sy-r(t*(1.5+math.sin(4*math.pi*p))*math.max(0,dy)) end
        end
        return sx,sy end, n=='corpo' and 48 or nil)
    end
    if f.katana then f.katana=warp(f.katana,function() return hand[1],hand[2] end) end
    frames[#frames+1]={f,0.13}
  end
  tags[#tags+1]={'run_'..dir[1],first,#frames}
end

local spr=Sprite(64,64) spr.layers[1].name=ORDER[1]
local L={pernas=spr.layers[1]}
for i=2,#ORDER do local l=spr:newLayer() l.name=ORDER[i] L[ORDER[i]]=l end
for i=2,#frames do spr:newEmptyFrame(i) end
for i,fr in ipairs(frames) do spr.frames[i].duration=fr[2] for n,img in pairs(fr[1]) do spr:newCel(L[n],i,img,Point(0,0)) end end
for _,t in ipairs(tags) do local tg=spr:newTag(t[2],t[3]) tg.name=t[1] end
spr:saveAs(A..NAME..'_anim.aseprite')

local function flat(i) local img=Image(64,64) img:drawSprite(spr,i) return img end
local sheet=Image(256,640)                          -- rows: idle S..N, run S..N ; 8 columns
for row,t in ipairs(tags) do for i=t[2],t[3] do sheet:drawImage(flat(i),Point((i-t[2])*64,(row-1)*64)) end end
local s=Sprite(256,640) s.cels[1].image=sheet s:saveCopyAs(A..NAME..'_sheet.png') s:close()
local g=Sprite(320,128) for i=2,4 do g:newEmptyFrame(i) end
for i=1,4 do local img=Image(320,128) img:clear(hex(0x8a8f9c))
  for d=1,5 do img:drawImage(flat((d-1)*4+i),Point((d-1)*64,0)) img:drawImage(flat(20+(d-1)*4+i),Point((d-1)*64,64)) end
  g:newCel(g.layers[1],i,img,Point(0,0)) g.frames[i].duration=0.13 end
g:resize(1280,512) g:saveCopyAs(A..NAME..'_preview.gif') g:close()
print(#frames,'frames')

local e=Sprite(64,64) for i=2,4 do e:newEmptyFrame(i) end
for i=1,4 do local img=Image(64,64) img:clear(hex(0x8a8f9c)) img:drawImage(flat(28+i),Point(0,0)) e:newCel(e.layers[1],i,img,Point(0,0)) e.frames[i].duration=0.13 end
e:resize(384,384) e:saveCopyAs(A..NAME..'_run_E.gif') e:close()
local st=Image(256,320) st:clear(hex(0x8a8f9c)) for d=1,5 do for i=1,4 do st:drawImage(flat(20+(d-1)*4+i),Point((i-1)*64,(d-1)*64)) end end
local q=Sprite(256,320) q.cels[1].image=st q:saveCopyAs("/tmp/claude-1000/s/088773929511/scratchpad/run.png") q:close()

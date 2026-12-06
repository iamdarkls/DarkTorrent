from PIL import Image, ImageDraw
im=Image.new("RGBA",(512,512),(22,26,38,255))
d=ImageDraw.Draw(im)
d.rounded_rectangle((36,36,476,476),radius=100,fill=(44,48,76,255))
d.line([(256,110),(256,320)],fill=(170,172,255),width=42)
d.line([(152,222),(256,326),(360,222)],fill=(170,172,255),width=42,joint="curve")
d.line([(145,390),(367,390)],fill=(170,172,255),width=32)
im.save("app-icon.png")

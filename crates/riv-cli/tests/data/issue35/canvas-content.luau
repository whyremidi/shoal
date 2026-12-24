local canvas
local paint
local square

return function()
  return {
    init = function(self, context)
      canvas = context:canvas({ width = 64, height = 64 })
      paint = Paint.with({ style = "fill", color = 0xFF00FF00 })
      square = Path.new()
      square:moveTo(Vector.xy(0, 0))
      square:lineTo(Vector.xy(64, 0))
      square:lineTo(Vector.xy(64, 64))
      square:lineTo(Vector.xy(0, 64))
      square:close()
      return true
    end,
    draw = function(self, renderer)
      local target = canvas:beginFrame()
      target:drawPath(square, paint)
      canvas:endFrame()
      renderer:drawImage(canvas.image, ImageSampler("clamp", "clamp", "bilinear"), "srcOver", 1)
    end,
  }
end

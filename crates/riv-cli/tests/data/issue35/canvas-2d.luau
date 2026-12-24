local paint
local square

return function()
  return {
    init = function(self, context)
      local canvas = context:canvas({ width = 64, height = 64 })
      assert(canvas.width == 64)
      paint = Paint.with({ style = "fill", color = 0xFF00FF00 })
      square = Path.new()
      square:moveTo(Vector.xy(20, 20))
      square:lineTo(Vector.xy(80, 20))
      square:lineTo(Vector.xy(80, 80))
      square:lineTo(Vector.xy(20, 80))
      square:close()
      return true
    end,
    draw = function(self, renderer)
      renderer:drawPath(square, paint)
    end,
  }
end

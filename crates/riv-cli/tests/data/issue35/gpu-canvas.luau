local canvas

return function()
  return {
    init = function(self, context)
      canvas = context:gpuCanvas({ width = 64, height = 64 })
      return true
    end,
    draw = function(self, renderer)
      local pass = canvas:beginRenderPass({
        color = { { loadOp = "clear", storeOp = "store", clearColor = { 0, 0, 1, 1 } } },
      })
      pass:finish()
      renderer:drawImage(canvas.image, ImageSampler("clamp", "clamp", "bilinear"), "srcOver", 1)
    end,
  }
end

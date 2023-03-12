# import target.release.libsoftware_renderer as lib
import ctypes

lib = ctypes.CDLL("target/release/libsoftware_renderer.so")
print(lib.__dir__())
hi = lib.init()

print(lib.stuff(hi))

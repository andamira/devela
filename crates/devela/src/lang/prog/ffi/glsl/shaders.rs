//
// - https://www.khronos.org/opengl/wiki/Built-in_Variable_(GLSL)
//
// - https://www.khronos.org/opengl/wiki/Built-in_Variable_(GLSL)#Fragment_shader_inputs
// - https://www.khronos.org/opengl/wiki/Built-in_Variable_(GLSL)#Fragment_shader_outputs
//
// IDEA: help with shader templates
//
// TODO:
// - concat shaders, use strings, rope, whatever.
// - save formulas in constants
//
// MAYBE just include them as files
// - https://github.com/zduny/shadertoy-cheatsheet/blob/master/color.glsl
// - https://gist.github.com/markknol/d06c0167c75ab5c6720fe9083e4319e1

#![allow(unused, reason = "WIP")]

// TODO e.g. make a collection as I'm using them Prelude
/*
/* constants */
const float epsilon = 0.0001;
const float pi = 3.14159265359;

const vec3 up = vec3(0.0, 1.0, 0.0);
const vec3 forward = vec3(0.0, 0.0, -1.0);
const vec3 right = vec3(1.0, 0.0, 0.0);

/* matrix */
mat4 rotationMatrix(in vec3 axis, in float angle) {
  axis = normalize(axis);
  float s = sin(angle);
  float c = cos(angle);
  float oc = 1.0 - c;
  return mat4(
      oc * axis.x * axis.x + c, oc * axis.x * axis.y - axis.z * s,
      oc * axis.z * axis.x + axis.y * s, 0.0, oc * axis.x * axis.y + axis.z * s,
      oc * axis.y * axis.y + c, oc * axis.y * axis.z - axis.x * s, 0.0,
      oc * axis.z * axis.x - axis.y * s, oc * axis.y * axis.z + axis.x * s,
      oc * axis.z * axis.z + c, 0.0, 0.0, 0.0, 0.0, 1.0);
}

mat4 translationMatrix(in vec3 translation) {
  return mat4(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
              translation.x, translation.y, translation.z, 1.0);
}

*/

// TODO
// https://github.com/zduny/shadertoy-cheatsheet
crate::CONST! { pub(crate),
    // identities
    G_COLOR_FNS = r#"
    vec3 toSRGB(in vec3 color) { return pow(color, vec3(1.0 / 2.2)); }
    vec3 toLinear(in vec3 color) { return pow(color, vec3(2.2)); }
    "#;

    // ONE = r#"The multiplicative identity 1."#;
    // ZERO = r#"The additive identity 0."#;
    // NEG_ONE = r#"The negative of the multiplicative identity -1."#;
    // NEG_ZERO = r#"The negative of the additive identity -0."#;
}

mat = bpy.data.materials.new(name="RandomColor")
mat.use_nodes = True


# initialize randomcolor node group
def randomcolor_node_group():
    randomcolor = mat.node_tree
    # start with a clean node tree
    for node in randomcolor.nodes:
        randomcolor.nodes.remove(node)
    # initialize randomcolor nodes
    # node Principled BSDF
    principled_bsdf = randomcolor.nodes.new("ShaderNodeBsdfPrincipled")
    principled_bsdf.distribution = "GGX"
    principled_bsdf.subsurface_method = "RANDOM_WALK"
    # Base Color
    principled_bsdf.inputs[0].default_value = (
        0.800000011920929,
        0.800000011920929,
        0.800000011920929,
        1.0,
    )
    # Subsurface
    principled_bsdf.inputs[1].default_value = 0.0
    # Subsurface Radius
    principled_bsdf.inputs[2].default_value = (
        1.0,
        0.20000000298023224,
        0.10000000149011612,
    )
    # Subsurface Color
    principled_bsdf.inputs[3].default_value = (
        0.800000011920929,
        0.800000011920929,
        0.800000011920929,
        1.0,
    )
    # Subsurface IOR
    principled_bsdf.inputs[4].default_value = 1.399999976158142
    # Subsurface Anisotropy
    principled_bsdf.inputs[5].default_value = 0.0
    # Metallic
    principled_bsdf.inputs[6].default_value = 0.0
    # Specular
    principled_bsdf.inputs[7].default_value = 0.5
    # Specular Tint
    principled_bsdf.inputs[8].default_value = 0.0
    # Roughness
    principled_bsdf.inputs[9].default_value = 0.5
    # Anisotropic
    principled_bsdf.inputs[10].default_value = 0.0
    # Anisotropic Rotation
    principled_bsdf.inputs[11].default_value = 0.0
    # Sheen
    principled_bsdf.inputs[12].default_value = 0.0
    # Sheen Tint
    principled_bsdf.inputs[13].default_value = 0.5
    # Clearcoat
    principled_bsdf.inputs[14].default_value = 0.0
    # Clearcoat Roughness
    principled_bsdf.inputs[15].default_value = 0.029999999329447746
    # IOR
    principled_bsdf.inputs[16].default_value = 1.4500000476837158
    # Transmission
    principled_bsdf.inputs[17].default_value = 0.0
    # Transmission Roughness
    principled_bsdf.inputs[18].default_value = 0.0
    # Emission
    principled_bsdf.inputs[19].default_value = (0.0, 0.0, 0.0, 1.0)
    # Emission Strength
    principled_bsdf.inputs[20].default_value = 1.0
    # Alpha
    principled_bsdf.inputs[21].default_value = 1.0
    # Normal
    principled_bsdf.inputs[22].default_value = (0.0, 0.0, 0.0)
    # Clearcoat Normal
    principled_bsdf.inputs[23].default_value = (0.0, 0.0, 0.0)
    # Tangent
    principled_bsdf.inputs[24].default_value = (0.0, 0.0, 0.0)
    # Weight
    principled_bsdf.inputs[25].default_value = 0.0

    # node Material Output
    material_output = randomcolor.nodes.new("ShaderNodeOutputMaterial")
    material_output.target = "ALL"
    # Displacement
    material_output.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Thickness
    material_output.inputs[3].default_value = 0.0

    # Set locations
    principled_bsdf.location = (10.0, 300.0)
    material_output.location = (300.0, 300.0)

    # Set dimensions
    principled_bsdf.width, principled_bsdf.height = 240.0, 100.0
    material_output.width, material_output.height = 140.0, 100.0

    # initialize randomcolor links
    # principled_bsdf.BSDF -> material_output.Surface
    randomcolor.links.new(principled_bsdf.outputs[0], material_output.inputs[0])


randomcolor_node_group()

# initialize moduleplate node group
def moduleplate_node_group():
    moduleplate = bpy.data.node_groups.new(type="GeometryNodeTree", name="ModulePlate")

    # initialize moduleplate nodes
    # node Frame.001
    frame_001 = moduleplate.nodes.new("NodeFrame")
    frame_001.label = "Module (1x1)"

    # node Frame.002
    frame_002 = moduleplate.nodes.new("NodeFrame")
    frame_002.label = "Extend to MxN modules"

    # node Frame
    frame = moduleplate.nodes.new("NodeFrame")
    frame.label = "Tolerance (reduce module size in XY plane)"

    # node Frame.003
    frame_003 = moduleplate.nodes.new("NodeFrame")
    frame_003.label = "Holes (if enabled)"

    # node Frame.006
    frame_006 = moduleplate.nodes.new("NodeFrame")
    frame_006.label = "Set origin to module centre (if enabled)"

    # node Frame.005
    frame_005 = moduleplate.nodes.new("NodeFrame")
    frame_005.label = "Set origin to the bottom of the module"

    # node Frame.004
    frame_004 = moduleplate.nodes.new("NodeFrame")
    frame_004.label = "UV (TODO: Fix)"

    # node Transform Geometry
    transform_geometry = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry.inputs[2].hide = True
    transform_geometry.inputs[3].hide = True
    # Rotation
    transform_geometry.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry.inputs[3].default_value = (1.0, 1.0, 1.0)

    # moduleplate inputs
    # input module_size
    moduleplate.inputs.new("NodeSocketFloat", "module_size")
    moduleplate.inputs[0].default_value = 0.15000000596046448
    moduleplate.inputs[0].min_value = 0.0
    moduleplate.inputs[0].max_value = 3.4028234663852886e38
    moduleplate.inputs[0].attribute_domain = "POINT"
    moduleplate.inputs[0].description = "Size of a single square module in the XY plane"

    # input module_thickness
    moduleplate.inputs.new("NodeSocketFloat", "module_thickness")
    moduleplate.inputs[1].default_value = 0.003000000026077032
    moduleplate.inputs[1].min_value = 0.0
    moduleplate.inputs[1].max_value = 3.4028234663852886e38
    moduleplate.inputs[1].attribute_domain = "POINT"
    moduleplate.inputs[1].description = "Thickness of module along Z axis"

    # input module_count_x
    moduleplate.inputs.new("NodeSocketInt", "module_count_x")
    moduleplate.inputs[2].default_value = 1
    moduleplate.inputs[2].min_value = 1
    moduleplate.inputs[2].max_value = 256
    moduleplate.inputs[2].attribute_domain = "POINT"
    moduleplate.inputs[2].description = "Number of combined module plates along X axis"

    # input module_count_y
    moduleplate.inputs.new("NodeSocketInt", "module_count_y")
    moduleplate.inputs[3].default_value = 1
    moduleplate.inputs[3].min_value = 1
    moduleplate.inputs[3].max_value = 256
    moduleplate.inputs[3].attribute_domain = "POINT"
    moduleplate.inputs[3].description = "Number of combined module plates along Y axis"

    # input module_centering
    moduleplate.inputs.new("NodeSocketBool", "module_centering")
    moduleplate.inputs[4].default_value = True
    moduleplate.inputs[4].attribute_domain = "POINT"

    # input module_size_tolerance
    moduleplate.inputs.new("NodeSocketFloat", "module_size_tolerance")
    moduleplate.inputs[5].default_value = 0.0010000000474974513
    moduleplate.inputs[5].min_value = 0.0
    moduleplate.inputs[5].max_value = 10000.0
    moduleplate.inputs[5].attribute_domain = "POINT"

    # input holes_enable
    moduleplate.inputs.new("NodeSocketBool", "holes_enable")
    moduleplate.inputs[6].default_value = True
    moduleplate.inputs[6].attribute_domain = "POINT"

    # input holes_offset
    moduleplate.inputs.new("NodeSocketFloat", "holes_offset")
    moduleplate.inputs[7].default_value = 0.014999999664723873
    moduleplate.inputs[7].min_value = 0.0
    moduleplate.inputs[7].max_value = 3.4028234663852886e38
    moduleplate.inputs[7].attribute_domain = "POINT"

    # input holes_diameter
    moduleplate.inputs.new("NodeSocketFloat", "holes_diameter")
    moduleplate.inputs[8].default_value = 0.00430000014603138
    moduleplate.inputs[8].min_value = 0.0
    moduleplate.inputs[8].max_value = 3.4028234663852886e38
    moduleplate.inputs[8].attribute_domain = "POINT"

    # input holes_resolution
    moduleplate.inputs.new("NodeSocketInt", "holes_resolution")
    moduleplate.inputs[9].default_value = 16
    moduleplate.inputs[9].min_value = 8
    moduleplate.inputs[9].max_value = 512
    moduleplate.inputs[9].attribute_domain = "POINT"

    # node Group Input.012
    group_input_012 = moduleplate.nodes.new("NodeGroupInput")
    group_input_012.outputs[2].hide = True
    group_input_012.outputs[3].hide = True
    group_input_012.outputs[4].hide = True
    group_input_012.outputs[5].hide = True
    group_input_012.outputs[6].hide = True
    group_input_012.outputs[7].hide = True
    group_input_012.outputs[8].hide = True
    group_input_012.outputs[9].hide = True
    group_input_012.outputs[10].hide = True

    # node Cube
    cube = moduleplate.nodes.new("GeometryNodeMeshCube")
    # Vertices X
    cube.inputs[1].default_value = 2
    # Vertices Y
    cube.inputs[2].default_value = 2
    # Vertices Z
    cube.inputs[3].default_value = 2

    # node Combine XYZ.011
    combine_xyz_011 = moduleplate.nodes.new("ShaderNodeCombineXYZ")

    # node Combine XYZ
    combine_xyz = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz.inputs[2].hide = True
    # Z
    combine_xyz.inputs[2].default_value = 0.0

    # node Group Input.016
    group_input_016 = moduleplate.nodes.new("NodeGroupInput")
    group_input_016.outputs[1].hide = True
    group_input_016.outputs[2].hide = True
    group_input_016.outputs[3].hide = True
    group_input_016.outputs[4].hide = True
    group_input_016.outputs[5].hide = True
    group_input_016.outputs[6].hide = True
    group_input_016.outputs[7].hide = True
    group_input_016.outputs[8].hide = True
    group_input_016.outputs[9].hide = True
    group_input_016.outputs[10].hide = True

    # node Math.019
    math_019 = moduleplate.nodes.new("ShaderNodeMath")
    math_019.operation = "MULTIPLY"
    # Value_001
    math_019.inputs[1].default_value = 0.5
    # Value_002
    math_019.inputs[2].default_value = 0.5

    # node Normal
    normal = moduleplate.nodes.new("GeometryNodeInputNormal")

    # node Separate XYZ
    separate_xyz = moduleplate.nodes.new("ShaderNodeSeparateXYZ")
    separate_xyz.outputs[2].hide = True

    # node Compare
    compare = moduleplate.nodes.new("FunctionNodeCompare")
    compare.data_type = "FLOAT"
    compare.operation = "GREATER_THAN"
    compare.mode = "ELEMENT"
    # B
    compare.inputs[1].default_value = 0.0
    # A_INT
    compare.inputs[2].default_value = 0
    # B_INT
    compare.inputs[3].default_value = 0
    # A_VEC3
    compare.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare.inputs[8].default_value = ""
    # B_STR
    compare.inputs[9].default_value = ""
    # C
    compare.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare.inputs[12].default_value = 0.0010000000474974513

    # node Group Input.001
    group_input_001 = moduleplate.nodes.new("NodeGroupInput")
    group_input_001.outputs[1].hide = True
    group_input_001.outputs[2].hide = True
    group_input_001.outputs[4].hide = True
    group_input_001.outputs[5].hide = True
    group_input_001.outputs[6].hide = True
    group_input_001.outputs[7].hide = True
    group_input_001.outputs[8].hide = True
    group_input_001.outputs[9].hide = True
    group_input_001.outputs[10].hide = True

    # node Math.001
    math_001 = moduleplate.nodes.new("ShaderNodeMath")
    math_001.operation = "ADD"
    # Value_001
    math_001.inputs[1].default_value = -1.0
    # Value_002
    math_001.inputs[2].default_value = 0.5

    # node Combine XYZ.002
    combine_xyz_002 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_002.inputs[0].hide = True
    combine_xyz_002.inputs[2].hide = True
    # X
    combine_xyz_002.inputs[0].default_value = 0.0
    # Z
    combine_xyz_002.inputs[2].default_value = 0.0

    # node Math.003
    math_003 = moduleplate.nodes.new("ShaderNodeMath")
    math_003.operation = "MULTIPLY"
    math_003.inputs[2].hide = True
    # Value_002
    math_003.inputs[2].default_value = 0.5

    # node Math.002
    math_002 = moduleplate.nodes.new("ShaderNodeMath")
    math_002.operation = "MULTIPLY"
    # Value_002
    math_002.inputs[2].default_value = 0.5

    # node Math
    math = moduleplate.nodes.new("ShaderNodeMath")
    math.operation = "ADD"
    # Value_001
    math.inputs[1].default_value = -1.0
    # Value_002
    math.inputs[2].default_value = 0.5

    # node Group Input
    group_input = moduleplate.nodes.new("NodeGroupInput")
    group_input.outputs[1].hide = True
    group_input.outputs[3].hide = True
    group_input.outputs[4].hide = True
    group_input.outputs[5].hide = True
    group_input.outputs[6].hide = True
    group_input.outputs[7].hide = True
    group_input.outputs[8].hide = True
    group_input.outputs[9].hide = True
    group_input.outputs[10].hide = True

    # node Combine XYZ.001
    combine_xyz_001 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_001.inputs[1].hide = True
    combine_xyz_001.inputs[2].hide = True
    # Y
    combine_xyz_001.inputs[1].default_value = 0.0
    # Z
    combine_xyz_001.inputs[2].default_value = 0.0

    # node Compare.001
    compare_001 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_001.data_type = "FLOAT"
    compare_001.operation = "GREATER_THAN"
    compare_001.mode = "ELEMENT"
    # B
    compare_001.inputs[1].default_value = 0.0
    # A_INT
    compare_001.inputs[2].default_value = 0
    # B_INT
    compare_001.inputs[3].default_value = 0
    # B_VEC3
    compare_001.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_001.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_001.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_001.inputs[8].default_value = ""
    # B_STR
    compare_001.inputs[9].default_value = ""
    # C
    compare_001.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_001.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_001.inputs[12].default_value = 0.0010000000474974513

    # node Set Position
    set_position = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Set Position.001
    set_position_001 = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position_001.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Set Position.004
    set_position_004 = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position_004.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Set Position.005
    set_position_005 = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position_005.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Combine XYZ.014
    combine_xyz_014 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_014.inputs[0].hide = True
    combine_xyz_014.inputs[2].hide = True
    # X
    combine_xyz_014.inputs[0].default_value = 0.0
    # Z
    combine_xyz_014.inputs[2].default_value = 0.0

    # node Combine XYZ.015
    combine_xyz_015 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_015.inputs[0].hide = True
    combine_xyz_015.inputs[2].hide = True
    # X
    combine_xyz_015.inputs[0].default_value = 0.0
    # Z
    combine_xyz_015.inputs[2].default_value = 0.0

    # node Math.021
    math_021 = moduleplate.nodes.new("ShaderNodeMath")
    math_021.operation = "MULTIPLY"
    # Value_001
    math_021.inputs[1].default_value = -1.0
    # Value_002
    math_021.inputs[2].default_value = 0.5

    # node Group Input.014
    group_input_014 = moduleplate.nodes.new("NodeGroupInput")
    group_input_014.outputs[0].hide = True
    group_input_014.outputs[1].hide = True
    group_input_014.outputs[2].hide = True
    group_input_014.outputs[3].hide = True
    group_input_014.outputs[4].hide = True
    group_input_014.outputs[6].hide = True
    group_input_014.outputs[7].hide = True
    group_input_014.outputs[8].hide = True
    group_input_014.outputs[9].hide = True
    group_input_014.outputs[10].hide = True

    # node Compare.005
    compare_005 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_005.data_type = "FLOAT"
    compare_005.operation = "GREATER_THAN"
    compare_005.mode = "ELEMENT"
    # B
    compare_005.inputs[1].default_value = 0.0
    # A_INT
    compare_005.inputs[2].default_value = 0
    # B_INT
    compare_005.inputs[3].default_value = 0
    # A_VEC3
    compare_005.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_005.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_005.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_005.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_005.inputs[8].default_value = ""
    # B_STR
    compare_005.inputs[9].default_value = ""
    # C
    compare_005.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_005.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_005.inputs[12].default_value = 0.0010000000474974513

    # node Compare.006
    compare_006 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_006.data_type = "FLOAT"
    compare_006.operation = "LESS_THAN"
    compare_006.mode = "ELEMENT"
    # B
    compare_006.inputs[1].default_value = 0.0
    # A_INT
    compare_006.inputs[2].default_value = 0
    # B_INT
    compare_006.inputs[3].default_value = 0
    # A_VEC3
    compare_006.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_006.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_006.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_006.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_006.inputs[8].default_value = ""
    # B_STR
    compare_006.inputs[9].default_value = ""
    # C
    compare_006.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_006.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_006.inputs[12].default_value = 0.0010000000474974513

    # node Separate XYZ.002
    separate_xyz_002 = moduleplate.nodes.new("ShaderNodeSeparateXYZ")
    separate_xyz_002.outputs[0].hide = True
    separate_xyz_002.outputs[2].hide = True

    # node Normal.001
    normal_001 = moduleplate.nodes.new("GeometryNodeInputNormal")

    # node Separate XYZ.003
    separate_xyz_003 = moduleplate.nodes.new("ShaderNodeSeparateXYZ")
    separate_xyz_003.outputs[1].hide = True
    separate_xyz_003.outputs[2].hide = True

    # node Compare.008
    compare_008 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_008.data_type = "FLOAT"
    compare_008.operation = "LESS_THAN"
    compare_008.mode = "ELEMENT"
    # B
    compare_008.inputs[1].default_value = 0.0
    # A_INT
    compare_008.inputs[2].default_value = 0
    # B_INT
    compare_008.inputs[3].default_value = 0
    # A_VEC3
    compare_008.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_008.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_008.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_008.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_008.inputs[8].default_value = ""
    # B_STR
    compare_008.inputs[9].default_value = ""
    # C
    compare_008.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_008.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_008.inputs[12].default_value = 0.0010000000474974513

    # node Compare.007
    compare_007 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_007.data_type = "FLOAT"
    compare_007.operation = "GREATER_THAN"
    compare_007.mode = "ELEMENT"
    # B
    compare_007.inputs[1].default_value = 0.0
    # A_INT
    compare_007.inputs[2].default_value = 0
    # B_INT
    compare_007.inputs[3].default_value = 0
    # A_VEC3
    compare_007.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_007.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_007.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_007.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_007.inputs[8].default_value = ""
    # B_STR
    compare_007.inputs[9].default_value = ""
    # C
    compare_007.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_007.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_007.inputs[12].default_value = 0.0010000000474974513

    # node Group Input.017
    group_input_017 = moduleplate.nodes.new("NodeGroupInput")
    group_input_017.outputs[0].hide = True
    group_input_017.outputs[1].hide = True
    group_input_017.outputs[2].hide = True
    group_input_017.outputs[3].hide = True
    group_input_017.outputs[4].hide = True
    group_input_017.outputs[6].hide = True
    group_input_017.outputs[7].hide = True
    group_input_017.outputs[8].hide = True
    group_input_017.outputs[9].hide = True
    group_input_017.outputs[10].hide = True

    # node Math.023
    math_023 = moduleplate.nodes.new("ShaderNodeMath")
    math_023.operation = "MULTIPLY"
    # Value_001
    math_023.inputs[1].default_value = -1.0
    # Value_002
    math_023.inputs[2].default_value = 0.5

    # node Combine XYZ.018
    combine_xyz_018 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_018.inputs[1].hide = True
    combine_xyz_018.inputs[2].hide = True
    # Y
    combine_xyz_018.inputs[1].default_value = 0.0
    # Z
    combine_xyz_018.inputs[2].default_value = 0.0

    # node Combine XYZ.017
    combine_xyz_017 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_017.inputs[1].hide = True
    combine_xyz_017.inputs[2].hide = True
    # Y
    combine_xyz_017.inputs[1].default_value = 0.0
    # Z
    combine_xyz_017.inputs[2].default_value = 0.0

    # node Set Position.007
    set_position_007 = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position_007.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Set Position.006
    set_position_006 = moduleplate.nodes.new("GeometryNodeSetPosition")
    # Position
    set_position_006.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Instance on Points.002
    instance_on_points_002 = moduleplate.nodes.new("GeometryNodeInstanceOnPoints")
    instance_on_points_002.inputs[3].hide = True
    instance_on_points_002.inputs[4].hide = True
    instance_on_points_002.inputs[5].hide = True
    instance_on_points_002.inputs[6].hide = True
    # Pick Instance
    instance_on_points_002.inputs[3].default_value = False
    # Instance Index
    instance_on_points_002.inputs[4].default_value = 0
    # Rotation
    instance_on_points_002.inputs[5].default_value = (0.0, 0.0, 0.0)
    # Scale
    instance_on_points_002.inputs[6].default_value = (1.0, 1.0, 1.0)

    # node Group Input.006
    group_input_006 = moduleplate.nodes.new("NodeGroupInput")
    group_input_006.outputs[0].hide = True
    group_input_006.outputs[1].hide = True
    group_input_006.outputs[2].hide = True
    group_input_006.outputs[3].hide = True
    group_input_006.outputs[4].hide = True
    group_input_006.outputs[5].hide = True
    group_input_006.outputs[7].hide = True
    group_input_006.outputs[8].hide = True
    group_input_006.outputs[9].hide = True
    group_input_006.outputs[10].hide = True

    # node Realize Instances
    realize_instances = moduleplate.nodes.new("GeometryNodeRealizeInstances")

    # node Merge by Distance
    merge_by_distance = moduleplate.nodes.new("GeometryNodeMergeByDistance")
    merge_by_distance.mode = "ALL"
    # Selection
    merge_by_distance.inputs[1].default_value = True
    # Distance
    merge_by_distance.inputs[2].default_value = 9.999999747378752e-05

    # node Mesh to Points
    mesh_to_points = moduleplate.nodes.new("GeometryNodeMeshToPoints")
    mesh_to_points.mode = "VERTICES"
    # Selection
    mesh_to_points.inputs[1].default_value = True
    # Position
    mesh_to_points.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Radius
    mesh_to_points.inputs[3].default_value = 0.05000000074505806

    # node Mesh to Points.001
    mesh_to_points_001 = moduleplate.nodes.new("GeometryNodeMeshToPoints")
    mesh_to_points_001.mode = "VERTICES"
    # Selection
    mesh_to_points_001.inputs[1].default_value = True
    # Position
    mesh_to_points_001.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Radius
    mesh_to_points_001.inputs[3].default_value = 0.05000000074505806

    # node Instance on Points
    instance_on_points = moduleplate.nodes.new("GeometryNodeInstanceOnPoints")
    instance_on_points.inputs[1].hide = True
    instance_on_points.inputs[3].hide = True
    instance_on_points.inputs[4].hide = True
    instance_on_points.inputs[5].hide = True
    instance_on_points.inputs[6].hide = True
    # Selection
    instance_on_points.inputs[1].default_value = True
    # Pick Instance
    instance_on_points.inputs[3].default_value = False
    # Instance Index
    instance_on_points.inputs[4].default_value = 0
    # Rotation
    instance_on_points.inputs[5].default_value = (0.0, 0.0, 0.0)
    # Scale
    instance_on_points.inputs[6].default_value = (1.0, 1.0, 1.0)

    # node Instance on Points.001
    instance_on_points_001 = moduleplate.nodes.new("GeometryNodeInstanceOnPoints")
    instance_on_points_001.inputs[1].hide = True
    instance_on_points_001.inputs[3].hide = True
    instance_on_points_001.inputs[4].hide = True
    instance_on_points_001.inputs[5].hide = True
    instance_on_points_001.inputs[6].hide = True
    # Selection
    instance_on_points_001.inputs[1].default_value = True
    # Pick Instance
    instance_on_points_001.inputs[3].default_value = False
    # Instance Index
    instance_on_points_001.inputs[4].default_value = 0
    # Rotation
    instance_on_points_001.inputs[5].default_value = (0.0, 0.0, 0.0)
    # Scale
    instance_on_points_001.inputs[6].default_value = (1.0, 1.0, 1.0)

    # node Transform Geometry.003
    transform_geometry_003 = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry_003.inputs[2].hide = True
    transform_geometry_003.inputs[3].hide = True
    # Rotation
    transform_geometry_003.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry_003.inputs[3].default_value = (1.0, 1.0, 1.0)

    # node Transform Geometry.004
    transform_geometry_004 = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry_004.inputs[2].hide = True
    transform_geometry_004.inputs[3].hide = True
    # Rotation
    transform_geometry_004.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry_004.inputs[3].default_value = (1.0, 1.0, 1.0)

    # node Group Input.005
    group_input_005 = moduleplate.nodes.new("NodeGroupInput")
    group_input_005.outputs[1].hide = True
    group_input_005.outputs[3].hide = True
    group_input_005.outputs[4].hide = True
    group_input_005.outputs[5].hide = True
    group_input_005.outputs[6].hide = True
    group_input_005.outputs[8].hide = True
    group_input_005.outputs[9].hide = True
    group_input_005.outputs[10].hide = True

    # node Math.006
    math_006 = moduleplate.nodes.new("ShaderNodeMath")
    math_006.operation = "MULTIPLY"
    # Value_002
    math_006.inputs[2].default_value = 0.5

    # node Math.005
    math_005 = moduleplate.nodes.new("ShaderNodeMath")
    math_005.operation = "MULTIPLY"
    # Value_001
    math_005.inputs[1].default_value = 2.0
    # Value_002
    math_005.inputs[2].default_value = 0.5

    # node Math.007
    math_007 = moduleplate.nodes.new("ShaderNodeMath")
    math_007.operation = "SUBTRACT"
    # Value_002
    math_007.inputs[2].default_value = 0.5

    # node Group Input.007
    group_input_007 = moduleplate.nodes.new("NodeGroupInput")
    group_input_007.outputs[1].hide = True
    group_input_007.outputs[2].hide = True
    group_input_007.outputs[4].hide = True
    group_input_007.outputs[5].hide = True
    group_input_007.outputs[6].hide = True
    group_input_007.outputs[8].hide = True
    group_input_007.outputs[9].hide = True
    group_input_007.outputs[10].hide = True

    # node Math.009
    math_009 = moduleplate.nodes.new("ShaderNodeMath")
    math_009.operation = "MULTIPLY"
    # Value_002
    math_009.inputs[2].default_value = 0.5

    # node Math.008
    math_008 = moduleplate.nodes.new("ShaderNodeMath")
    math_008.operation = "MULTIPLY"
    # Value_001
    math_008.inputs[1].default_value = 2.0
    # Value_002
    math_008.inputs[2].default_value = 0.5

    # node Math.010
    math_010 = moduleplate.nodes.new("ShaderNodeMath")
    math_010.operation = "SUBTRACT"
    # Value_002
    math_010.inputs[2].default_value = 0.5

    # node Combine XYZ.006
    combine_xyz_006 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_006.inputs[0].hide = True
    combine_xyz_006.inputs[2].hide = True
    # X
    combine_xyz_006.inputs[0].default_value = 0.0
    # Z
    combine_xyz_006.inputs[2].default_value = 0.0

    # node Combine XYZ.005
    combine_xyz_005 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_005.inputs[1].hide = True
    combine_xyz_005.inputs[2].hide = True
    # Y
    combine_xyz_005.inputs[1].default_value = 0.0
    # Z
    combine_xyz_005.inputs[2].default_value = 0.0

    # node Duplicate Elements.001
    duplicate_elements_001 = moduleplate.nodes.new("GeometryNodeDuplicateElements")
    duplicate_elements_001.domain = "POINT"
    # Selection
    duplicate_elements_001.inputs[1].default_value = True
    # Amount
    duplicate_elements_001.inputs[2].default_value = 1

    # node Group Input.002
    group_input_002 = moduleplate.nodes.new("NodeGroupInput")
    group_input_002.outputs[1].hide = True
    group_input_002.outputs[2].hide = True
    group_input_002.outputs[3].hide = True
    group_input_002.outputs[4].hide = True
    group_input_002.outputs[5].hide = True
    group_input_002.outputs[6].hide = True
    group_input_002.outputs[8].hide = True
    group_input_002.outputs[9].hide = True
    group_input_002.outputs[10].hide = True

    # node Math.004
    math_004 = moduleplate.nodes.new("ShaderNodeMath")
    math_004.operation = "SUBTRACT"
    # Value_002
    math_004.inputs[2].default_value = 0.5

    # node Points.001
    points_001 = moduleplate.nodes.new("GeometryNodePoints")
    # Count
    points_001.inputs[0].default_value = 1
    # Radius
    points_001.inputs[2].default_value = 0.05000000074505806

    # node Points.002
    points_002 = moduleplate.nodes.new("GeometryNodePoints")
    # Count
    points_002.inputs[0].default_value = 1
    # Radius
    points_002.inputs[2].default_value = 0.05000000074505806

    # node Math.013
    math_013 = moduleplate.nodes.new("ShaderNodeMath")
    math_013.operation = "MULTIPLY"
    # Value_001
    math_013.inputs[1].default_value = 2.0
    # Value_002
    math_013.inputs[2].default_value = 0.5

    # node Combine XYZ.007
    combine_xyz_007 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_007.inputs[0].hide = True
    combine_xyz_007.inputs[2].hide = True
    # X
    combine_xyz_007.inputs[0].default_value = 0.0
    # Z
    combine_xyz_007.inputs[2].default_value = 0.0

    # node Combine XYZ.008
    combine_xyz_008 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_008.inputs[1].hide = True
    combine_xyz_008.inputs[2].hide = True
    # Y
    combine_xyz_008.inputs[1].default_value = 0.0
    # Z
    combine_xyz_008.inputs[2].default_value = 0.0

    # node Points
    points = moduleplate.nodes.new("GeometryNodePoints")
    # Count
    points.inputs[0].default_value = 1
    # Position
    points.inputs[1].default_value = (0.0, 0.0, 0.0)
    # Radius
    points.inputs[2].default_value = 0.05000000074505806

    # node Join Geometry.002
    join_geometry_002 = moduleplate.nodes.new("GeometryNodeJoinGeometry")

    # node Join Geometry.001
    join_geometry_001 = moduleplate.nodes.new("GeometryNodeJoinGeometry")

    # node Transform Geometry.002
    transform_geometry_002 = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry_002.inputs[2].hide = True
    transform_geometry_002.inputs[3].hide = True
    # Rotation
    transform_geometry_002.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry_002.inputs[3].default_value = (1.0, 1.0, 1.0)

    # node Transform Geometry.001
    transform_geometry_001 = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry_001.inputs[2].hide = True
    transform_geometry_001.inputs[3].hide = True
    # Rotation
    transform_geometry_001.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry_001.inputs[3].default_value = (1.0, 1.0, 1.0)

    # node Combine XYZ.009
    combine_xyz_009 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_009.inputs[2].hide = True
    # Z
    combine_xyz_009.inputs[2].default_value = 0.0

    # node Mesh Line.001
    mesh_line_001 = moduleplate.nodes.new("GeometryNodeMeshLine")
    mesh_line_001.mode = "OFFSET"
    # Resolution
    mesh_line_001.inputs[1].default_value = 1.0
    # Start Location
    mesh_line_001.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Mesh Line
    mesh_line = moduleplate.nodes.new("GeometryNodeMeshLine")
    mesh_line.mode = "OFFSET"
    # Resolution
    mesh_line.inputs[1].default_value = 1.0
    # Start Location
    mesh_line.inputs[2].default_value = (0.0, 0.0, 0.0)

    # node Combine XYZ.003
    combine_xyz_003 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_003.inputs[1].hide = True
    combine_xyz_003.inputs[2].hide = True
    # Y
    combine_xyz_003.inputs[1].default_value = 0.0
    # Z
    combine_xyz_003.inputs[2].default_value = 0.0

    # node Combine XYZ.004
    combine_xyz_004 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_004.inputs[0].hide = True
    combine_xyz_004.inputs[2].hide = True
    # X
    combine_xyz_004.inputs[0].default_value = 0.0
    # Z
    combine_xyz_004.inputs[2].default_value = 0.0

    # node Group Input.003
    group_input_003 = moduleplate.nodes.new("NodeGroupInput")
    group_input_003.outputs[1].hide = True
    group_input_003.outputs[4].hide = True
    group_input_003.outputs[5].hide = True
    group_input_003.outputs[6].hide = True
    group_input_003.outputs[7].hide = True
    group_input_003.outputs[8].hide = True
    group_input_003.outputs[9].hide = True
    group_input_003.outputs[10].hide = True

    # node Duplicate Elements
    duplicate_elements = moduleplate.nodes.new("GeometryNodeDuplicateElements")
    duplicate_elements.domain = "POINT"
    # Selection
    duplicate_elements.inputs[1].default_value = True
    # Amount
    duplicate_elements.inputs[2].default_value = 1

    # node Join Geometry
    join_geometry = moduleplate.nodes.new("GeometryNodeJoinGeometry")

    # node Join Geometry.003
    join_geometry_003 = moduleplate.nodes.new("GeometryNodeJoinGeometry")

    # node Math.017
    math_017 = moduleplate.nodes.new("ShaderNodeMath")
    math_017.operation = "MULTIPLY"
    # Value_002
    math_017.inputs[2].default_value = 0.5

    # node Math.015
    math_015 = moduleplate.nodes.new("ShaderNodeMath")
    math_015.operation = "MULTIPLY"
    # Value_002
    math_015.inputs[2].default_value = 0.5

    # node Group Input.010
    group_input_010 = moduleplate.nodes.new("NodeGroupInput")
    group_input_010.outputs[1].hide = True
    group_input_010.outputs[4].hide = True
    group_input_010.outputs[5].hide = True
    group_input_010.outputs[6].hide = True
    group_input_010.outputs[7].hide = True
    group_input_010.outputs[8].hide = True
    group_input_010.outputs[9].hide = True
    group_input_010.outputs[10].hide = True

    # node Math.018
    math_018 = moduleplate.nodes.new("ShaderNodeMath")
    math_018.operation = "MULTIPLY"
    # Value_001
    math_018.inputs[1].default_value = -0.5
    # Value_002
    math_018.inputs[2].default_value = 0.5

    # node Math.016
    math_016 = moduleplate.nodes.new("ShaderNodeMath")
    math_016.operation = "MULTIPLY"
    # Value_001
    math_016.inputs[1].default_value = -0.5
    # Value_002
    math_016.inputs[2].default_value = 0.5

    # node Combine XYZ.010
    combine_xyz_010 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_010.inputs[2].hide = True
    # Z
    combine_xyz_010.inputs[2].default_value = 0.0

    # node Vector Math
    vector_math = moduleplate.nodes.new("ShaderNodeVectorMath")
    vector_math.operation = "MULTIPLY"
    # Vector_002
    vector_math.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    vector_math.inputs[3].default_value = 1.0

    # node Group Input.013
    group_input_013 = moduleplate.nodes.new("NodeGroupInput")
    group_input_013.outputs[0].hide = True
    group_input_013.outputs[1].hide = True
    group_input_013.outputs[2].hide = True
    group_input_013.outputs[3].hide = True
    group_input_013.outputs[5].hide = True
    group_input_013.outputs[6].hide = True
    group_input_013.outputs[7].hide = True
    group_input_013.outputs[8].hide = True
    group_input_013.outputs[9].hide = True
    group_input_013.outputs[10].hide = True

    # node Math.022
    math_022 = moduleplate.nodes.new("ShaderNodeMath")
    math_022.operation = "MULTIPLY"
    # Value_001
    math_022.inputs[1].default_value = 0.5
    # Value_002
    math_022.inputs[2].default_value = 0.5

    # node Combine XYZ.016
    combine_xyz_016 = moduleplate.nodes.new("ShaderNodeCombineXYZ")
    combine_xyz_016.inputs[0].hide = True
    combine_xyz_016.inputs[1].hide = True
    # X
    combine_xyz_016.inputs[0].default_value = 0.0
    # Y
    combine_xyz_016.inputs[1].default_value = 0.0

    # node Group Input.011
    group_input_011 = moduleplate.nodes.new("NodeGroupInput")
    group_input_011.outputs[0].hide = True
    group_input_011.outputs[2].hide = True
    group_input_011.outputs[3].hide = True
    group_input_011.outputs[4].hide = True
    group_input_011.outputs[5].hide = True
    group_input_011.outputs[6].hide = True
    group_input_011.outputs[7].hide = True
    group_input_011.outputs[8].hide = True
    group_input_011.outputs[9].hide = True
    group_input_011.outputs[10].hide = True

    # node Vector Math.001
    vector_math_001 = moduleplate.nodes.new("ShaderNodeVectorMath")
    vector_math_001.operation = "ADD"
    # Vector_002
    vector_math_001.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    vector_math_001.inputs[3].default_value = 1.0

    # node Mesh Boolean
    mesh_boolean = moduleplate.nodes.new("GeometryNodeMeshBoolean")
    mesh_boolean.operation = "DIFFERENCE"
    # Self Intersection
    mesh_boolean.inputs[2].default_value = False
    # Hole Tolerant
    mesh_boolean.inputs[3].default_value = False

    # node Math.011
    math_011 = moduleplate.nodes.new("ShaderNodeMath")
    math_011.operation = "MULTIPLY"
    # Value_001
    math_011.inputs[1].default_value = 0.5
    # Value_002
    math_011.inputs[2].default_value = 0.5

    # node Group Input.008
    group_input_008 = moduleplate.nodes.new("NodeGroupInput")
    group_input_008.outputs[0].hide = True
    group_input_008.outputs[2].hide = True
    group_input_008.outputs[3].hide = True
    group_input_008.outputs[4].hide = True
    group_input_008.outputs[5].hide = True
    group_input_008.outputs[6].hide = True
    group_input_008.outputs[7].hide = True
    group_input_008.outputs[10].hide = True

    # node Cylinder
    cylinder = moduleplate.nodes.new("GeometryNodeMeshCylinder")
    cylinder.fill_type = "NONE"
    # Side Segments
    cylinder.inputs[1].default_value = 1
    # Fill Segments
    cylinder.inputs[2].default_value = 1

    # node Compare.004
    compare_004 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_004.data_type = "FLOAT"
    compare_004.operation = "EQUAL"
    compare_004.mode = "ELEMENT"
    # B
    compare_004.inputs[1].default_value = 1.0
    # A_INT
    compare_004.inputs[2].default_value = 0
    # B_INT
    compare_004.inputs[3].default_value = 0
    # A_VEC3
    compare_004.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_004.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_004.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_004.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_004.inputs[8].default_value = ""
    # B_STR
    compare_004.inputs[9].default_value = ""
    # C
    compare_004.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_004.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_004.inputs[12].default_value = 0.0

    # node Separate XYZ.004
    separate_xyz_004 = moduleplate.nodes.new("ShaderNodeSeparateXYZ")
    separate_xyz_004.outputs[1].hide = True
    separate_xyz_004.outputs[2].hide = True

    # node Normal.003
    normal_003 = moduleplate.nodes.new("GeometryNodeInputNormal")

    # node Geometry to Instance
    geometry_to_instance = moduleplate.nodes.new("GeometryNodeGeometryToInstance")

    # node Transform Geometry.005
    transform_geometry_005 = moduleplate.nodes.new("GeometryNodeTransform")
    transform_geometry_005.inputs[2].hide = True
    transform_geometry_005.inputs[3].hide = True
    # Rotation
    transform_geometry_005.inputs[2].default_value = (0.0, 0.0, 0.0)
    # Scale
    transform_geometry_005.inputs[3].default_value = (1.0, 1.0, 1.0)

    # moduleplate outputs
    # output Geometry
    moduleplate.outputs.new("NodeSocketGeometry", "Geometry")
    moduleplate.outputs[0].attribute_domain = "POINT"

    # output UV Map
    moduleplate.outputs.new("NodeSocketVector", "UV Map")
    moduleplate.outputs[1].default_value = (0.0, 0.0, 0.0)
    moduleplate.outputs[1].min_value = -3.4028234663852886e38
    moduleplate.outputs[1].max_value = 3.4028234663852886e38
    moduleplate.outputs[1].default_attribute_name = "UV Map"
    moduleplate.outputs[1].attribute_domain = "POINT"

    # node Group Output
    group_output = moduleplate.nodes.new("NodeGroupOutput")

    # node Store Named Attribute
    store_named_attribute = moduleplate.nodes.new("GeometryNodeStoreNamedAttribute")
    store_named_attribute.data_type = "BOOLEAN"
    store_named_attribute.domain = "EDGE"
    # Name
    store_named_attribute.inputs[2].default_value = "seam_holes"
    # Value_Vector
    store_named_attribute.inputs[3].default_value = (0.0, 0.0, 0.0)
    # Value_Float
    store_named_attribute.inputs[4].default_value = 0.0
    # Value_Color
    store_named_attribute.inputs[5].default_value = (0.0, 0.0, 0.0, 0.0)
    # Value_Bool
    store_named_attribute.inputs[6].default_value = True
    # Value_Int
    store_named_attribute.inputs[7].default_value = 0

    # node Named Attribute
    named_attribute = moduleplate.nodes.new("GeometryNodeInputNamedAttribute")
    named_attribute.data_type = "BOOLEAN"
    # Name
    named_attribute.inputs[0].default_value = "seam_holes"

    # node Edge Angle
    edge_angle = moduleplate.nodes.new("GeometryNodeInputMeshEdgeAngle")
    edge_angle.outputs[1].hide = True

    # node Compare.002
    compare_002 = moduleplate.nodes.new("FunctionNodeCompare")
    compare_002.data_type = "FLOAT"
    compare_002.operation = "EQUAL"
    compare_002.mode = "ELEMENT"
    # B
    compare_002.inputs[1].default_value = 1.5707963705062866
    # A_INT
    compare_002.inputs[2].default_value = 0
    # B_INT
    compare_002.inputs[3].default_value = 0
    # A_VEC3
    compare_002.inputs[4].default_value = (0.0, 0.0, 0.0)
    # B_VEC3
    compare_002.inputs[5].default_value = (0.0, 0.0, 0.0)
    # A_COL
    compare_002.inputs[6].default_value = (0.0, 0.0, 0.0, 0.0)
    # B_COL
    compare_002.inputs[7].default_value = (0.0, 0.0, 0.0, 0.0)
    # A_STR
    compare_002.inputs[8].default_value = ""
    # B_STR
    compare_002.inputs[9].default_value = ""
    # C
    compare_002.inputs[10].default_value = 0.8999999761581421
    # Angle
    compare_002.inputs[11].default_value = 0.08726649731397629
    # Epsilon
    compare_002.inputs[12].default_value = 0.0010000000474974513

    # node Boolean Math
    boolean_math = moduleplate.nodes.new("FunctionNodeBooleanMath")
    boolean_math.operation = "OR"

    # node UV Unwrap
    uv_unwrap = moduleplate.nodes.new("GeometryNodeUVUnwrap")
    uv_unwrap.method = "ANGLE_BASED"
    # Selection
    uv_unwrap.inputs[0].default_value = True
    # Margin
    uv_unwrap.inputs[2].default_value = 0.0
    # Fill Holes
    uv_unwrap.inputs[3].default_value = False

    # Set parents
    transform_geometry.parent = frame_001
    group_input_012.parent = frame_001
    cube.parent = frame_001
    combine_xyz_011.parent = frame_001
    combine_xyz.parent = frame_001
    group_input_016.parent = frame_001
    math_019.parent = frame_001
    normal.parent = frame_002
    separate_xyz.parent = frame_002
    compare.parent = frame_002
    group_input_001.parent = frame_002
    math_001.parent = frame_002
    combine_xyz_002.parent = frame_002
    math_003.parent = frame_002
    math_002.parent = frame_002
    math.parent = frame_002
    group_input.parent = frame_002
    combine_xyz_001.parent = frame_002
    compare_001.parent = frame_002
    set_position.parent = frame_002
    set_position_001.parent = frame_002
    set_position_004.parent = frame
    set_position_005.parent = frame
    combine_xyz_014.parent = frame
    combine_xyz_015.parent = frame
    math_021.parent = frame
    group_input_014.parent = frame
    compare_005.parent = frame
    compare_006.parent = frame
    separate_xyz_002.parent = frame
    normal_001.parent = frame
    separate_xyz_003.parent = frame
    compare_008.parent = frame
    compare_007.parent = frame
    group_input_017.parent = frame
    math_023.parent = frame
    combine_xyz_018.parent = frame
    combine_xyz_017.parent = frame
    set_position_007.parent = frame
    set_position_006.parent = frame
    instance_on_points_002.parent = frame_003
    group_input_006.parent = frame_003
    realize_instances.parent = frame_003
    merge_by_distance.parent = frame_003
    mesh_to_points.parent = frame_003
    mesh_to_points_001.parent = frame_003
    instance_on_points.parent = frame_003
    instance_on_points_001.parent = frame_003
    transform_geometry_003.parent = frame_003
    transform_geometry_004.parent = frame_003
    group_input_005.parent = frame_003
    math_006.parent = frame_003
    math_005.parent = frame_003
    math_007.parent = frame_003
    group_input_007.parent = frame_003
    math_009.parent = frame_003
    math_008.parent = frame_003
    math_010.parent = frame_003
    combine_xyz_006.parent = frame_003
    combine_xyz_005.parent = frame_003
    duplicate_elements_001.parent = frame_003
    group_input_002.parent = frame_003
    math_004.parent = frame_003
    points_001.parent = frame_003
    points_002.parent = frame_003
    math_013.parent = frame_003
    combine_xyz_007.parent = frame_003
    combine_xyz_008.parent = frame_003
    points.parent = frame_003
    join_geometry_002.parent = frame_003
    join_geometry_001.parent = frame_003
    transform_geometry_002.parent = frame_003
    transform_geometry_001.parent = frame_003
    combine_xyz_009.parent = frame_003
    mesh_line_001.parent = frame_003
    mesh_line.parent = frame_003
    combine_xyz_003.parent = frame_003
    combine_xyz_004.parent = frame_003
    group_input_003.parent = frame_003
    duplicate_elements.parent = frame_003
    join_geometry.parent = frame_003
    join_geometry_003.parent = frame_003
    math_017.parent = frame_006
    math_015.parent = frame_006
    group_input_010.parent = frame_006
    math_018.parent = frame_006
    math_016.parent = frame_006
    combine_xyz_010.parent = frame_006
    vector_math.parent = frame_006
    group_input_013.parent = frame_006
    math_022.parent = frame_005
    combine_xyz_016.parent = frame_005
    group_input_011.parent = frame_005
    vector_math_001.parent = frame_005
    mesh_boolean.parent = frame_003
    math_011.parent = frame_003
    group_input_008.parent = frame_003
    cylinder.parent = frame_003
    compare_004.parent = frame_003
    separate_xyz_004.parent = frame_003
    normal_003.parent = frame_003
    geometry_to_instance.parent = frame_003
    store_named_attribute.parent = frame_003
    named_attribute.parent = frame_004
    edge_angle.parent = frame_004
    compare_002.parent = frame_004
    boolean_math.parent = frame_004
    uv_unwrap.parent = frame_004

    # Set locations
    frame_001.location = (-1701.015625, 2826.263916015625)
    frame_002.location = (586.299560546875, 3193.323486328125)
    frame.location = (690.0616455078125, 3223.078857421875)
    frame_003.location = (6039.291015625, 1796.3240966796875)
    frame_006.location = (5953.107421875, 1001.6423950195312)
    frame_005.location = (5875.15283203125, 1099.40576171875)
    frame_004.location = (7962.634765625, 893.534423828125)
    transform_geometry.location = (-632.6036376953125, 45.062469482421875)
    group_input_012.location = (-1202.6036376953125, 32.562469482421875)
    cube.location = (-822.6036376953125, 77.06246948242188)
    combine_xyz_011.location = (-1012.6036376953125, 55.062469482421875)
    combine_xyz.location = (-818.9298095703125, -152.18344116210938)
    group_input_016.location = (-1198.9298095703125, -175.68344116210938)
    math_019.location = (-1008.9298095703125, -124.6834487915039)
    normal.location = (-2600.792236328125, -688.3894653320312)
    separate_xyz.location = (-2410.792236328125, -663.8894653320312)
    compare.location = (-2202.9609375, -691.4400024414062)
    group_input_001.location = (-1986.91650390625, -769.8660888671875)
    math_001.location = (-1796.91650390625, -729.8660888671875)
    combine_xyz_002.location = (-1416.91650390625, -768.3660888671875)
    math_003.location = (-1606.91650390625, -729.8660888671875)
    math_002.location = (-1602.591796875, -519.2313232421875)
    math.location = (-1792.591796875, -519.2313232421875)
    group_input.location = (-1982.591796875, -559.2313232421875)
    combine_xyz_001.location = (-1412.591796875, -557.7313232421875)
    compare_001.location = (-2202.9609375, -522.4400024414062)
    set_position.location = (-1199.119384765625, -285.128173828125)
    set_position_001.location = (-950.6165161132812, -579.2698974609375)
    set_position_004.location = (1901.6348876953125, -1149.798095703125)
    set_position_005.location = (1685.6138916015625, -881.1987915039062)
    combine_xyz_014.location = (1484.8563232421875, -1016.313232421875)
    combine_xyz_015.location = (1484.8563232421875, -1143.90771484375)
    math_021.location = (1288.50830078125, -1038.09423828125)
    group_input_014.location = (1093.5130615234375, -1161.686279296875)
    compare_005.location = (907.4673461914062, -1027.34765625)
    compare_006.location = (907.4673461914062, -1196.34765625)
    separate_xyz_002.location = (715.796142578125, -1170.029541015625)
    normal_001.location = (-706.6566162109375, -1023.052978515625)
    separate_xyz_003.location = (-472.5413513183594, -866.019775390625)
    compare_008.location = (-280.8701477050781, -892.3379516601562)
    compare_007.location = (-280.8701477050781, -723.337890625)
    group_input_017.location = (-94.82441711425781, -857.676513671875)
    math_023.location = (100.17082214355469, -734.08447265625)
    combine_xyz_018.location = (296.5188293457031, -839.89794921875)
    combine_xyz_017.location = (296.5188293457031, -712.303466796875)
    set_position_007.location = (497.2763977050781, -577.1890869140625)
    set_position_006.location = (713.2974243164062, -845.788330078125)
    instance_on_points_002.location = (-3476.369140625, -1264.945556640625)
    group_input_006.location = (-3797.7763671875, -1308.520751953125)
    realize_instances.location = (-4827.376953125, -879.7869873046875)
    merge_by_distance.location = (-4637.376953125, -842.7869873046875)
    mesh_to_points.location = (-6536.9853515625, -649.318603515625)
    mesh_to_points_001.location = (-6535.70166015625, -1161.8203125)
    instance_on_points.location = (-6352.9990234375, -483.599365234375)
    instance_on_points_001.location = (-6352.9990234375, -1325.7928466796875)
    transform_geometry_003.location = (-5339.39794921875, -402.599365234375)
    transform_geometry_004.location = (-5339.39794921875, -1244.7928466796875)
    group_input_005.location = (-6144.2470703125, -629.9935302734375)
    math_006.location = (-5954.2470703125, -550.1070556640625)
    math_005.location = (-5951.7841796875, -720.726318359375)
    math_007.location = (-5728.86572265625, -627.933349609375)
    group_input_007.location = (-6142.41357421875, -1407.496826171875)
    math_009.location = (-5952.41357421875, -1327.6103515625)
    math_008.location = (-5949.951171875, -1498.2296142578125)
    math_010.location = (-5727.0322265625, -1405.4366455078125)
    combine_xyz_006.location = (-5532.04443359375, -1406.0213623046875)
    combine_xyz_005.location = (-5533.8779296875, -628.5179443359375)
    duplicate_elements_001.location = (-5602.50048828125, -1182.634521484375)
    group_input_002.location = (-8944.658203125, -1104.2965087890625)
    math_004.location = (-8488.068359375, -1026.1923828125)
    points_001.location = (-7983.822265625, -1082.4669189453125)
    points_002.location = (-7983.822265625, -948.4669189453125)
    math_013.location = (-8724.419921875, -1199.1781005859375)
    combine_xyz_007.location = (-8221.30078125, -995.046142578125)
    combine_xyz_008.location = (-8221.30078125, -1127.0455322265625)
    points.location = (-7983.822265625, -720.71728515625)
    join_geometry_002.location = (-7760.1640625, -1061.3992919921875)
    join_geometry_001.location = (-7760.1640625, -925.5980224609375)
    transform_geometry_002.location = (-7495.4501953125, -900.9609375)
    transform_geometry_001.location = (-7495.4501953125, -1035.23095703125)
    combine_xyz_009.location = (-7760.4423828125, -1207.90234375)
    mesh_line_001.location = (-6726.9853515625, -780.756591796875)
    mesh_line.location = (-6725.7021484375, -1024.68505859375)
    combine_xyz_003.location = (-6915.7021484375, -1110.3203125)
    combine_xyz_004.location = (-6916.65283203125, -920.182373046875)
    group_input_003.location = (-7114.283203125, -981.017822265625)
    duplicate_elements.location = (-5602.50048828125, -340.4410400390625)
    join_geometry.location = (-5017.376953125, -874.7869873046875)
    join_geometry_003.location = (-6112.875, -908.308837890625)
    math_017.location = (-1634.18310546875, -509.2121276855469)
    math_015.location = (-1634.18310546875, -340.2121276855469)
    group_input_010.location = (-1836.93603515625, -470.1422119140625)
    math_018.location = (-1456.55908203125, -508.96429443359375)
    math_016.location = (-1456.55908203125, -339.96429443359375)
    combine_xyz_010.location = (-1208.8779296875, -456.9739074707031)
    vector_math.location = (-1012.79833984375, -386.2425842285156)
    group_input_013.location = (-1212.09765625, -387.7550354003906)
    math_022.location = (-926.01953125, -149.020263671875)
    combine_xyz_016.location = (-751.80712890625, -131.4840087890625)
    group_input_011.location = (-1102.30224609375, -227.88442993164062)
    vector_math_001.location = (-505.8935546875, -193.17498779296875)
    mesh_boolean.location = (-2533.68994140625, -626.8739013671875)
    math_011.location = (-5413.71044921875, -1934.98095703125)
    group_input_008.location = (-5593.56103515625, -1769.2479248046875)
    cylinder.location = (-5150.81787109375, -1749.5826416015625)
    compare_004.location = (-4549.70556640625, -1834.489013671875)
    separate_xyz_004.location = (-4739.70556640625, -1882.989013671875)
    normal_003.location = (-4929.70556640625, -1896.489013671875)
    geometry_to_instance.location = (-3925.556884765625, -1573.0072021484375)
    transform_geometry_005.location = (5759.48681640625, 1190.765625)
    group_output.location = (7592.89453125, 1184.2882080078125)
    store_named_attribute.location = (-4323.96484375, -1700.503173828125)
    named_attribute.location = (-1488.96826171875, -138.58251953125)
    edge_angle.location = (-1693.16845703125, -33.33734130859375)
    compare_002.location = (-1488.494140625, 47.50390625)
    boolean_math.location = (-1185.81103515625, 7.9971923828125)
    uv_unwrap.location = (-984.39453125, 82.75079345703125)

    # Set dimensions
    frame_001.width, frame_001.height = 770.0, 425.0
    frame_002.width, frame_002.height = 1850.0, 669.0
    frame.width, frame.height = 2809.0, 843.0
    frame_003.width, frame_003.height = 6611.0, 1819.0001220703125
    frame_006.width, frame_006.height = 1024.0, 394.0
    frame_005.width, frame_005.height = 796.0, 263.0
    frame_004.width, frame_004.height = 909.0, 418.0
    transform_geometry.width, transform_geometry.height = 140.0, 100.0
    group_input_012.width, group_input_012.height = 140.0, 100.0
    cube.width, cube.height = 140.0, 100.0
    combine_xyz_011.width, combine_xyz_011.height = 140.0, 100.0
    combine_xyz.width, combine_xyz.height = 140.0, 100.0
    group_input_016.width, group_input_016.height = 140.0, 100.0
    math_019.width, math_019.height = 140.0, 100.0
    normal.width, normal.height = 140.0, 100.0
    separate_xyz.width, separate_xyz.height = 140.0, 100.0
    compare.width, compare.height = 140.0, 100.0
    group_input_001.width, group_input_001.height = 140.0, 100.0
    math_001.width, math_001.height = 140.0, 100.0
    combine_xyz_002.width, combine_xyz_002.height = 140.0, 100.0
    math_003.width, math_003.height = 140.0, 100.0
    math_002.width, math_002.height = 140.0, 100.0
    math.width, math.height = 140.0, 100.0
    group_input.width, group_input.height = 140.0, 100.0
    combine_xyz_001.width, combine_xyz_001.height = 140.0, 100.0
    compare_001.width, compare_001.height = 140.0, 100.0
    set_position.width, set_position.height = 140.0, 100.0
    set_position_001.width, set_position_001.height = 140.0, 100.0
    set_position_004.width, set_position_004.height = 140.0, 100.0
    set_position_005.width, set_position_005.height = 140.0, 100.0
    combine_xyz_014.width, combine_xyz_014.height = 140.0, 100.0
    combine_xyz_015.width, combine_xyz_015.height = 140.0, 100.0
    math_021.width, math_021.height = 140.0, 100.0
    group_input_014.width, group_input_014.height = 140.0, 100.0
    compare_005.width, compare_005.height = 140.0, 100.0
    compare_006.width, compare_006.height = 140.0, 100.0
    separate_xyz_002.width, separate_xyz_002.height = 140.0, 100.0
    normal_001.width, normal_001.height = 140.0, 100.0
    separate_xyz_003.width, separate_xyz_003.height = 140.0, 100.0
    compare_008.width, compare_008.height = 140.0, 100.0
    compare_007.width, compare_007.height = 140.0, 100.0
    group_input_017.width, group_input_017.height = 140.0, 100.0
    math_023.width, math_023.height = 140.0, 100.0
    combine_xyz_018.width, combine_xyz_018.height = 140.0, 100.0
    combine_xyz_017.width, combine_xyz_017.height = 140.0, 100.0
    set_position_007.width, set_position_007.height = 140.0, 100.0
    set_position_006.width, set_position_006.height = 140.0, 100.0
    instance_on_points_002.width, instance_on_points_002.height = 140.0, 100.0
    group_input_006.width, group_input_006.height = 140.0, 100.0
    realize_instances.width, realize_instances.height = 140.0, 100.0
    merge_by_distance.width, merge_by_distance.height = 140.0, 100.0
    mesh_to_points.width, mesh_to_points.height = 140.0, 100.0
    mesh_to_points_001.width, mesh_to_points_001.height = 140.0, 100.0
    instance_on_points.width, instance_on_points.height = 140.0, 100.0
    instance_on_points_001.width, instance_on_points_001.height = 140.0, 100.0
    transform_geometry_003.width, transform_geometry_003.height = 140.0, 100.0
    transform_geometry_004.width, transform_geometry_004.height = 140.0, 100.0
    group_input_005.width, group_input_005.height = 140.0, 100.0
    math_006.width, math_006.height = 140.0, 100.0
    math_005.width, math_005.height = 140.0, 100.0
    math_007.width, math_007.height = 140.0, 100.0
    group_input_007.width, group_input_007.height = 140.0, 100.0
    math_009.width, math_009.height = 140.0, 100.0
    math_008.width, math_008.height = 140.0, 100.0
    math_010.width, math_010.height = 140.0, 100.0
    combine_xyz_006.width, combine_xyz_006.height = 140.0, 100.0
    combine_xyz_005.width, combine_xyz_005.height = 140.0, 100.0
    duplicate_elements_001.width, duplicate_elements_001.height = 140.0, 100.0
    group_input_002.width, group_input_002.height = 140.0, 100.0
    math_004.width, math_004.height = 140.0, 100.0
    points_001.width, points_001.height = 140.0, 100.0
    points_002.width, points_002.height = 140.0, 100.0
    math_013.width, math_013.height = 140.0, 100.0
    combine_xyz_007.width, combine_xyz_007.height = 140.0, 100.0
    combine_xyz_008.width, combine_xyz_008.height = 140.0, 100.0
    points.width, points.height = 140.0, 100.0
    join_geometry_002.width, join_geometry_002.height = 140.0, 100.0
    join_geometry_001.width, join_geometry_001.height = 140.0, 100.0
    transform_geometry_002.width, transform_geometry_002.height = 140.0, 100.0
    transform_geometry_001.width, transform_geometry_001.height = 140.0, 100.0
    combine_xyz_009.width, combine_xyz_009.height = 140.0, 100.0
    mesh_line_001.width, mesh_line_001.height = 140.0, 100.0
    mesh_line.width, mesh_line.height = 140.0, 100.0
    combine_xyz_003.width, combine_xyz_003.height = 140.0, 100.0
    combine_xyz_004.width, combine_xyz_004.height = 140.0, 100.0
    group_input_003.width, group_input_003.height = 140.0, 100.0
    duplicate_elements.width, duplicate_elements.height = 140.0, 100.0
    join_geometry.width, join_geometry.height = 140.0, 100.0
    join_geometry_003.width, join_geometry_003.height = 140.0, 100.0
    math_017.width, math_017.height = 140.0, 100.0
    math_015.width, math_015.height = 140.0, 100.0
    group_input_010.width, group_input_010.height = 140.0, 100.0
    math_018.width, math_018.height = 140.0, 100.0
    math_016.width, math_016.height = 140.0, 100.0
    combine_xyz_010.width, combine_xyz_010.height = 140.0, 100.0
    vector_math.width, vector_math.height = 140.0, 100.0
    group_input_013.width, group_input_013.height = 140.0, 100.0
    math_022.width, math_022.height = 140.0, 100.0
    combine_xyz_016.width, combine_xyz_016.height = 140.0, 100.0
    group_input_011.width, group_input_011.height = 140.0, 100.0
    vector_math_001.width, vector_math_001.height = 140.0, 100.0
    mesh_boolean.width, mesh_boolean.height = 140.0, 100.0
    math_011.width, math_011.height = 140.0, 100.0
    group_input_008.width, group_input_008.height = 140.0, 100.0
    cylinder.width, cylinder.height = 140.0, 100.0
    compare_004.width, compare_004.height = 140.0, 100.0
    separate_xyz_004.width, separate_xyz_004.height = 140.0, 100.0
    normal_003.width, normal_003.height = 140.0, 100.0
    geometry_to_instance.width, geometry_to_instance.height = 160.0, 100.0
    transform_geometry_005.width, transform_geometry_005.height = 140.0, 100.0
    group_output.width, group_output.height = 140.0, 100.0
    store_named_attribute.width, store_named_attribute.height = 166.968994140625, 100.0
    named_attribute.width, named_attribute.height = 140.0, 100.0
    edge_angle.width, edge_angle.height = 140.0, 100.0
    compare_002.width, compare_002.height = 140.0, 100.0
    boolean_math.width, boolean_math.height = 140.0, 100.0
    uv_unwrap.width, uv_unwrap.height = 140.0, 100.0

    # initialize moduleplate links
    # combine_xyz_011.Vector -> cube.Size
    moduleplate.links.new(combine_xyz_011.outputs[0], cube.inputs[0])
    # group_input_012.module_size -> combine_xyz_011.X
    moduleplate.links.new(group_input_012.outputs[0], combine_xyz_011.inputs[0])
    # group_input_012.module_size -> combine_xyz_011.Y
    moduleplate.links.new(group_input_012.outputs[0], combine_xyz_011.inputs[1])
    # group_input_012.module_thickness -> combine_xyz_011.Z
    moduleplate.links.new(group_input_012.outputs[1], combine_xyz_011.inputs[2])
    # cube.Mesh -> transform_geometry.Geometry
    moduleplate.links.new(cube.outputs[0], transform_geometry.inputs[0])
    # combine_xyz.Vector -> transform_geometry.Translation
    moduleplate.links.new(combine_xyz.outputs[0], transform_geometry.inputs[1])
    # normal.Normal -> compare_001.A
    moduleplate.links.new(normal.outputs[0], compare_001.inputs[4])
    # normal.Normal -> separate_xyz.Vector
    moduleplate.links.new(normal.outputs[0], separate_xyz.inputs[0])
    # separate_xyz.X -> compare_001.A
    moduleplate.links.new(separate_xyz.outputs[0], compare_001.inputs[0])
    # math.Value -> math_002.Value
    moduleplate.links.new(math.outputs[0], math_002.inputs[1])
    # group_input.module_size -> math_002.Value
    moduleplate.links.new(group_input.outputs[0], math_002.inputs[0])
    # group_input.module_count_x -> math.Value
    moduleplate.links.new(group_input.outputs[2], math.inputs[0])
    # math_001.Value -> math_003.Value
    moduleplate.links.new(math_001.outputs[0], math_003.inputs[1])
    # group_input_001.module_size -> math_003.Value
    moduleplate.links.new(group_input_001.outputs[0], math_003.inputs[0])
    # group_input_001.module_count_y -> math_001.Value
    moduleplate.links.new(group_input_001.outputs[3], math_001.inputs[0])
    # separate_xyz.Y -> compare.A
    moduleplate.links.new(separate_xyz.outputs[1], compare.inputs[0])
    # transform_geometry.Geometry -> set_position.Geometry
    moduleplate.links.new(transform_geometry.outputs[0], set_position.inputs[0])
    # math_002.Value -> combine_xyz_001.X
    moduleplate.links.new(math_002.outputs[0], combine_xyz_001.inputs[0])
    # combine_xyz_001.Vector -> set_position.Offset
    moduleplate.links.new(combine_xyz_001.outputs[0], set_position.inputs[3])
    # compare_001.Result -> set_position.Selection
    moduleplate.links.new(compare_001.outputs[0], set_position.inputs[1])
    # math_003.Value -> combine_xyz_002.Y
    moduleplate.links.new(math_003.outputs[0], combine_xyz_002.inputs[1])
    # combine_xyz_002.Vector -> set_position_001.Offset
    moduleplate.links.new(combine_xyz_002.outputs[0], set_position_001.inputs[3])
    # set_position.Geometry -> set_position_001.Geometry
    moduleplate.links.new(set_position.outputs[0], set_position_001.inputs[0])
    # compare.Result -> set_position_001.Selection
    moduleplate.links.new(compare.outputs[0], set_position_001.inputs[1])
    # boolean_math.Boolean -> uv_unwrap.Seam
    moduleplate.links.new(boolean_math.outputs[0], uv_unwrap.inputs[1])
    # geometry_to_instance.Instances -> instance_on_points_002.Instance
    moduleplate.links.new(
        geometry_to_instance.outputs[0], instance_on_points_002.inputs[2]
    )
    # instance_on_points_002.Instances -> mesh_boolean.Mesh 2
    moduleplate.links.new(instance_on_points_002.outputs[0], mesh_boolean.inputs[1])
    # group_input_008.holes_resolution -> cylinder.Vertices
    moduleplate.links.new(group_input_008.outputs[9], cylinder.inputs[0])
    # math_013.Value -> math_004.Value
    moduleplate.links.new(math_013.outputs[0], math_004.inputs[1])
    # group_input_002.module_size -> math_004.Value
    moduleplate.links.new(group_input_002.outputs[0], math_004.inputs[0])
    # group_input_002.holes_offset -> math_013.Value
    moduleplate.links.new(group_input_002.outputs[7], math_013.inputs[0])
    # math_004.Value -> combine_xyz_008.X
    moduleplate.links.new(math_004.outputs[0], combine_xyz_008.inputs[0])
    # combine_xyz_008.Vector -> points_001.Position
    moduleplate.links.new(combine_xyz_008.outputs[0], points_001.inputs[1])
    # points.Geometry -> join_geometry_002.Geometry
    moduleplate.links.new(points.outputs[0], join_geometry_002.inputs[0])
    # points_001.Geometry -> join_geometry_002.Geometry
    moduleplate.links.new(points_001.outputs[0], join_geometry_002.inputs[0])
    # join_geometry_002.Geometry -> transform_geometry_001.Geometry
    moduleplate.links.new(
        join_geometry_002.outputs[0], transform_geometry_001.inputs[0]
    )
    # group_input_006.holes_enable -> instance_on_points_002.Selection
    moduleplate.links.new(group_input_006.outputs[6], instance_on_points_002.inputs[1])
    # combine_xyz_009.Vector -> transform_geometry_001.Translation
    moduleplate.links.new(combine_xyz_009.outputs[0], transform_geometry_001.inputs[1])
    # mesh_line.Mesh -> mesh_to_points_001.Mesh
    moduleplate.links.new(mesh_line.outputs[0], mesh_to_points_001.inputs[0])
    # mesh_to_points_001.Points -> instance_on_points_001.Points
    moduleplate.links.new(
        mesh_to_points_001.outputs[0], instance_on_points_001.inputs[0]
    )
    # transform_geometry_001.Geometry -> instance_on_points_001.Instance
    moduleplate.links.new(
        transform_geometry_001.outputs[0], instance_on_points_001.inputs[2]
    )
    # group_input_003.module_count_x -> mesh_line.Count
    moduleplate.links.new(group_input_003.outputs[2], mesh_line.inputs[0])
    # group_input_003.module_size -> combine_xyz_003.X
    moduleplate.links.new(group_input_003.outputs[0], combine_xyz_003.inputs[0])
    # combine_xyz_003.Vector -> mesh_line.Offset
    moduleplate.links.new(combine_xyz_003.outputs[0], mesh_line.inputs[3])
    # points.Geometry -> join_geometry_001.Geometry
    moduleplate.links.new(points.outputs[0], join_geometry_001.inputs[0])
    # math_004.Value -> combine_xyz_007.Y
    moduleplate.links.new(math_004.outputs[0], combine_xyz_007.inputs[1])
    # combine_xyz_007.Vector -> points_002.Position
    moduleplate.links.new(combine_xyz_007.outputs[0], points_002.inputs[1])
    # points_002.Geometry -> join_geometry_001.Geometry
    moduleplate.links.new(points_002.outputs[0], join_geometry_001.inputs[0])
    # combine_xyz_009.Vector -> transform_geometry_002.Translation
    moduleplate.links.new(combine_xyz_009.outputs[0], transform_geometry_002.inputs[1])
    # join_geometry_001.Geometry -> transform_geometry_002.Geometry
    moduleplate.links.new(
        join_geometry_001.outputs[0], transform_geometry_002.inputs[0]
    )
    # transform_geometry_002.Geometry -> instance_on_points.Points
    moduleplate.links.new(
        transform_geometry_002.outputs[0], instance_on_points.inputs[0]
    )
    # mesh_line_001.Mesh -> mesh_to_points.Mesh
    moduleplate.links.new(mesh_line_001.outputs[0], mesh_to_points.inputs[0])
    # combine_xyz_004.Vector -> mesh_line_001.Offset
    moduleplate.links.new(combine_xyz_004.outputs[0], mesh_line_001.inputs[3])
    # mesh_to_points.Points -> instance_on_points.Instance
    moduleplate.links.new(mesh_to_points.outputs[0], instance_on_points.inputs[2])
    # merge_by_distance.Geometry -> instance_on_points_002.Points
    moduleplate.links.new(
        merge_by_distance.outputs[0], instance_on_points_002.inputs[0]
    )
    # instance_on_points.Instances -> duplicate_elements.Geometry
    moduleplate.links.new(instance_on_points.outputs[0], duplicate_elements.inputs[0])
    # duplicate_elements.Geometry -> transform_geometry_003.Geometry
    moduleplate.links.new(
        duplicate_elements.outputs[0], transform_geometry_003.inputs[0]
    )
    # combine_xyz_005.Vector -> transform_geometry_003.Translation
    moduleplate.links.new(combine_xyz_005.outputs[0], transform_geometry_003.inputs[1])
    # group_input_005.module_size -> math_006.Value
    moduleplate.links.new(group_input_005.outputs[0], math_006.inputs[0])
    # math_007.Value -> combine_xyz_005.X
    moduleplate.links.new(math_007.outputs[0], combine_xyz_005.inputs[0])
    # math_006.Value -> math_007.Value
    moduleplate.links.new(math_006.outputs[0], math_007.inputs[0])
    # group_input_005.holes_offset -> math_005.Value
    moduleplate.links.new(group_input_005.outputs[7], math_005.inputs[0])
    # math_005.Value -> math_007.Value
    moduleplate.links.new(math_005.outputs[0], math_007.inputs[1])
    # group_input_005.module_count_x -> math_006.Value
    moduleplate.links.new(group_input_005.outputs[2], math_006.inputs[1])
    # duplicate_elements_001.Geometry -> transform_geometry_004.Geometry
    moduleplate.links.new(
        duplicate_elements_001.outputs[0], transform_geometry_004.inputs[0]
    )
    # combine_xyz_006.Vector -> transform_geometry_004.Translation
    moduleplate.links.new(combine_xyz_006.outputs[0], transform_geometry_004.inputs[1])
    # group_input_007.module_size -> math_009.Value
    moduleplate.links.new(group_input_007.outputs[0], math_009.inputs[0])
    # math_009.Value -> math_010.Value
    moduleplate.links.new(math_009.outputs[0], math_010.inputs[0])
    # group_input_007.holes_offset -> math_008.Value
    moduleplate.links.new(group_input_007.outputs[7], math_008.inputs[0])
    # math_008.Value -> math_010.Value
    moduleplate.links.new(math_008.outputs[0], math_010.inputs[1])
    # instance_on_points_001.Instances -> duplicate_elements_001.Geometry
    moduleplate.links.new(
        instance_on_points_001.outputs[0], duplicate_elements_001.inputs[0]
    )
    # group_input_007.module_count_y -> math_009.Value
    moduleplate.links.new(group_input_007.outputs[3], math_009.inputs[1])
    # math_010.Value -> combine_xyz_006.Y
    moduleplate.links.new(math_010.outputs[0], combine_xyz_006.inputs[1])
    # realize_instances.Geometry -> merge_by_distance.Geometry
    moduleplate.links.new(realize_instances.outputs[0], merge_by_distance.inputs[0])
    # join_geometry.Geometry -> realize_instances.Geometry
    moduleplate.links.new(join_geometry.outputs[0], realize_instances.inputs[0])
    # group_input_008.holes_diameter -> math_011.Value
    moduleplate.links.new(group_input_008.outputs[8], math_011.inputs[0])
    # math_011.Value -> cylinder.Radius
    moduleplate.links.new(math_011.outputs[0], cylinder.inputs[3])
    # math_019.Value -> combine_xyz.X
    moduleplate.links.new(math_019.outputs[0], combine_xyz.inputs[0])
    # math_019.Value -> combine_xyz.Y
    moduleplate.links.new(math_019.outputs[0], combine_xyz.inputs[1])
    # group_input_002.holes_offset -> combine_xyz_009.X
    moduleplate.links.new(group_input_002.outputs[7], combine_xyz_009.inputs[0])
    # group_input_002.holes_offset -> combine_xyz_009.Y
    moduleplate.links.new(group_input_002.outputs[7], combine_xyz_009.inputs[1])
    # mesh_boolean.Mesh -> transform_geometry_005.Geometry
    moduleplate.links.new(mesh_boolean.outputs[0], transform_geometry_005.inputs[0])
    # group_input_010.module_count_x -> math_015.Value
    moduleplate.links.new(group_input_010.outputs[2], math_015.inputs[1])
    # group_input_010.module_size -> math_015.Value
    moduleplate.links.new(group_input_010.outputs[0], math_015.inputs[0])
    # math_015.Value -> math_016.Value
    moduleplate.links.new(math_015.outputs[0], math_016.inputs[0])
    # math_016.Value -> combine_xyz_010.X
    moduleplate.links.new(math_016.outputs[0], combine_xyz_010.inputs[0])
    # math_017.Value -> math_018.Value
    moduleplate.links.new(math_017.outputs[0], math_018.inputs[0])
    # group_input_010.module_count_y -> math_017.Value
    moduleplate.links.new(group_input_010.outputs[3], math_017.inputs[1])
    # group_input_010.module_size -> math_017.Value
    moduleplate.links.new(group_input_010.outputs[0], math_017.inputs[0])
    # math_018.Value -> combine_xyz_010.Y
    moduleplate.links.new(math_018.outputs[0], combine_xyz_010.inputs[1])
    # compare_005.Result -> set_position_005.Selection
    moduleplate.links.new(compare_005.outputs[0], set_position_005.inputs[1])
    # group_input_014.module_size_tolerance -> math_021.Value
    moduleplate.links.new(group_input_014.outputs[5], math_021.inputs[0])
    # combine_xyz_014.Vector -> set_position_005.Offset
    moduleplate.links.new(combine_xyz_014.outputs[0], set_position_005.inputs[3])
    # compare_006.Result -> set_position_004.Selection
    moduleplate.links.new(compare_006.outputs[0], set_position_004.inputs[1])
    # combine_xyz_015.Vector -> set_position_004.Offset
    moduleplate.links.new(combine_xyz_015.outputs[0], set_position_004.inputs[3])
    # set_position_005.Geometry -> set_position_004.Geometry
    moduleplate.links.new(set_position_005.outputs[0], set_position_004.inputs[0])
    # separate_xyz_002.Y -> compare_006.A
    moduleplate.links.new(separate_xyz_002.outputs[1], compare_006.inputs[0])
    # separate_xyz_002.Y -> compare_005.A
    moduleplate.links.new(separate_xyz_002.outputs[1], compare_005.inputs[0])
    # group_input_014.module_size_tolerance -> combine_xyz_015.Y
    moduleplate.links.new(group_input_014.outputs[5], combine_xyz_015.inputs[1])
    # math_021.Value -> combine_xyz_014.Y
    moduleplate.links.new(math_021.outputs[0], combine_xyz_014.inputs[1])
    # set_position_004.Geometry -> mesh_boolean.Mesh 1
    moduleplate.links.new(set_position_004.outputs[0], mesh_boolean.inputs[0])
    # group_input_008.module_thickness -> cylinder.Depth
    moduleplate.links.new(group_input_008.outputs[1], cylinder.inputs[4])
    # normal_001.Normal -> separate_xyz_002.Vector
    moduleplate.links.new(normal_001.outputs[0], separate_xyz_002.inputs[0])
    # math_022.Value -> combine_xyz_016.Z
    moduleplate.links.new(math_022.outputs[0], combine_xyz_016.inputs[2])
    # vector_math_001.Vector -> transform_geometry_005.Translation
    moduleplate.links.new(vector_math_001.outputs[0], transform_geometry_005.inputs[1])
    # group_input_016.module_size -> math_019.Value
    moduleplate.links.new(group_input_016.outputs[0], math_019.inputs[0])
    # compare_007.Result -> set_position_007.Selection
    moduleplate.links.new(compare_007.outputs[0], set_position_007.inputs[1])
    # group_input_017.module_size_tolerance -> math_023.Value
    moduleplate.links.new(group_input_017.outputs[5], math_023.inputs[0])
    # combine_xyz_017.Vector -> set_position_007.Offset
    moduleplate.links.new(combine_xyz_017.outputs[0], set_position_007.inputs[3])
    # compare_008.Result -> set_position_006.Selection
    moduleplate.links.new(compare_008.outputs[0], set_position_006.inputs[1])
    # combine_xyz_018.Vector -> set_position_006.Offset
    moduleplate.links.new(combine_xyz_018.outputs[0], set_position_006.inputs[3])
    # set_position_007.Geometry -> set_position_006.Geometry
    moduleplate.links.new(set_position_007.outputs[0], set_position_006.inputs[0])
    # set_position_006.Geometry -> set_position_005.Geometry
    moduleplate.links.new(set_position_006.outputs[0], set_position_005.inputs[0])
    # set_position_001.Geometry -> set_position_007.Geometry
    moduleplate.links.new(set_position_001.outputs[0], set_position_007.inputs[0])
    # math_023.Value -> combine_xyz_017.X
    moduleplate.links.new(math_023.outputs[0], combine_xyz_017.inputs[0])
    # group_input_017.module_size_tolerance -> combine_xyz_018.X
    moduleplate.links.new(group_input_017.outputs[5], combine_xyz_018.inputs[0])
    # separate_xyz_003.X -> compare_007.A
    moduleplate.links.new(separate_xyz_003.outputs[0], compare_007.inputs[0])
    # separate_xyz_003.X -> compare_008.A
    moduleplate.links.new(separate_xyz_003.outputs[0], compare_008.inputs[0])
    # normal_001.Normal -> separate_xyz_003.Vector
    moduleplate.links.new(normal_001.outputs[0], separate_xyz_003.inputs[0])
    # group_input_003.module_size -> combine_xyz_004.Y
    moduleplate.links.new(group_input_003.outputs[0], combine_xyz_004.inputs[1])
    # group_input_003.module_count_y -> mesh_line_001.Count
    moduleplate.links.new(group_input_003.outputs[3], mesh_line_001.inputs[0])
    # instance_on_points.Instances -> join_geometry_003.Geometry
    moduleplate.links.new(instance_on_points.outputs[0], join_geometry_003.inputs[0])
    # instance_on_points_001.Instances -> join_geometry_003.Geometry
    moduleplate.links.new(
        instance_on_points_001.outputs[0], join_geometry_003.inputs[0]
    )
    # join_geometry_003.Geometry -> join_geometry.Geometry
    moduleplate.links.new(join_geometry_003.outputs[0], join_geometry.inputs[0])
    # transform_geometry_003.Geometry -> join_geometry.Geometry
    moduleplate.links.new(transform_geometry_003.outputs[0], join_geometry.inputs[0])
    # transform_geometry_004.Geometry -> join_geometry.Geometry
    moduleplate.links.new(transform_geometry_004.outputs[0], join_geometry.inputs[0])
    # group_input_011.module_thickness -> math_022.Value
    moduleplate.links.new(group_input_011.outputs[1], math_022.inputs[0])
    # combine_xyz_010.Vector -> vector_math.Vector
    moduleplate.links.new(combine_xyz_010.outputs[0], vector_math.inputs[1])
    # vector_math.Vector -> vector_math_001.Vector
    moduleplate.links.new(vector_math.outputs[0], vector_math_001.inputs[1])
    # combine_xyz_016.Vector -> vector_math_001.Vector
    moduleplate.links.new(combine_xyz_016.outputs[0], vector_math_001.inputs[0])
    # group_input_013.module_centering -> vector_math.Vector
    moduleplate.links.new(group_input_013.outputs[4], vector_math.inputs[0])
    # store_named_attribute.Geometry -> geometry_to_instance.Geometry
    moduleplate.links.new(
        store_named_attribute.outputs[0], geometry_to_instance.inputs[0]
    )
    # cylinder.Mesh -> store_named_attribute.Geometry
    moduleplate.links.new(cylinder.outputs[0], store_named_attribute.inputs[0])
    # compare_004.Result -> store_named_attribute.Selection
    moduleplate.links.new(compare_004.outputs[0], store_named_attribute.inputs[1])
    # separate_xyz_004.X -> compare_004.A
    moduleplate.links.new(separate_xyz_004.outputs[0], compare_004.inputs[0])
    # normal_003.Normal -> separate_xyz_004.Vector
    moduleplate.links.new(normal_003.outputs[0], separate_xyz_004.inputs[0])
    # uv_unwrap.UV -> group_output.UV Map
    moduleplate.links.new(uv_unwrap.outputs[0], group_output.inputs[1])
    # transform_geometry_005.Geometry -> group_output.Geometry
    moduleplate.links.new(transform_geometry_005.outputs[0], group_output.inputs[0])
    # named_attribute.Attribute -> boolean_math.Boolean
    moduleplate.links.new(named_attribute.outputs[3], boolean_math.inputs[1])
    # edge_angle.Unsigned Angle -> compare_002.A
    moduleplate.links.new(edge_angle.outputs[0], compare_002.inputs[0])
    # compare_002.Result -> boolean_math.Boolean
    moduleplate.links.new(compare_002.outputs[0], boolean_math.inputs[0])
    return moduleplate


moduleplate = moduleplate_node_group()

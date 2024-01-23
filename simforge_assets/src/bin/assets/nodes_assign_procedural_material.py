# initialize assignproceduralmaterial node group
def assignproceduralmaterial_node_group():
    assignproceduralmaterial = bpy.data.node_groups.new(
        type="GeometryNodeTree", name="AssignProceduralMaterial"
    )

    # initialize assignproceduralmaterial nodes
    # assignproceduralmaterial inputs
    # input Geometry
    assignproceduralmaterial.inputs.new("NodeSocketGeometry", "Geometry")
    assignproceduralmaterial.inputs[0].attribute_domain = "POINT"

    # input random_seed
    assignproceduralmaterial.inputs.new("NodeSocketInt", "random_seed")
    assignproceduralmaterial.inputs[1].default_value = 0
    assignproceduralmaterial.inputs[1].min_value = 0
    assignproceduralmaterial.inputs[1].max_value = 2147483647
    assignproceduralmaterial.inputs[1].attribute_domain = "POINT"

    # input material
    assignproceduralmaterial.inputs.new("NodeSocketMaterial", "material")
    assignproceduralmaterial.inputs[2].attribute_domain = "POINT"

    # input material_randomness_name
    assignproceduralmaterial.inputs.new("NodeSocketString", "material_randomness_name")
    assignproceduralmaterial.inputs[3].attribute_domain = "POINT"

    # node Group Input
    group_input = assignproceduralmaterial.nodes.new("NodeGroupInput")
    group_input.outputs[1].hide = True
    group_input.outputs[3].hide = True

    # node Set Material
    set_material = assignproceduralmaterial.nodes.new("GeometryNodeSetMaterial")
    # Selection
    set_material.inputs[1].default_value = True

    # node Random Value.004
    random_value_004 = assignproceduralmaterial.nodes.new("FunctionNodeRandomValue")
    random_value_004.data_type = "FLOAT"
    # Min
    random_value_004.inputs[0].default_value = (0.0, 0.0, 0.0)
    # Max
    random_value_004.inputs[1].default_value = (1.0, 1.0, 1.0)
    # Min_001
    random_value_004.inputs[2].default_value = 0.0
    # Max_001
    random_value_004.inputs[3].default_value = 1.0
    # Min_002
    random_value_004.inputs[4].default_value = 3
    # Max_002
    random_value_004.inputs[5].default_value = 10
    # Probability
    random_value_004.inputs[6].default_value = 0.5

    # node Integer.004
    integer_004 = assignproceduralmaterial.nodes.new("FunctionNodeInputInt")

    # node Group Input.001
    group_input_001 = assignproceduralmaterial.nodes.new("NodeGroupInput")
    group_input_001.outputs[0].hide = True
    group_input_001.outputs[2].hide = True
    group_input_001.outputs[3].hide = True
    group_input_001.outputs[4].hide = True

    # assignproceduralmaterial outputs
    # output Geometry
    assignproceduralmaterial.outputs.new("NodeSocketGeometry", "Geometry")
    assignproceduralmaterial.outputs[0].attribute_domain = "POINT"

    # node Group Output
    group_output = assignproceduralmaterial.nodes.new("NodeGroupOutput")

    # node Group Input.002
    group_input_002 = assignproceduralmaterial.nodes.new("NodeGroupInput")
    group_input_002.outputs[0].hide = True
    group_input_002.outputs[1].hide = True
    group_input_002.outputs[2].hide = True
    group_input_002.outputs[4].hide = True

    # node Store Named Attribute
    store_named_attribute = assignproceduralmaterial.nodes.new(
        "GeometryNodeStoreNamedAttribute"
    )
    store_named_attribute.data_type = "FLOAT"
    store_named_attribute.domain = "POINT"
    # Selection
    store_named_attribute.inputs[1].default_value = True
    # Value_Vector
    store_named_attribute.inputs[3].default_value = (0.0, 0.0, 0.0)
    # Value_Color
    store_named_attribute.inputs[5].default_value = (0.0, 0.0, 0.0, 0.0)
    # Value_Bool
    store_named_attribute.inputs[6].default_value = False
    # Value_Int
    store_named_attribute.inputs[7].default_value = 0

    # Set locations
    group_input.location = (-340.0, 0.0)
    set_material.location = (-43.227291107177734, 13.040915489196777)
    random_value_004.location = (-48.49143981933594, 267.0694885253906)
    integer_004.location = (-287.2368469238281, 215.0142822265625)
    group_input_001.location = (-286.6630859375, 121.16092681884766)
    group_output.location = (412.6180114746094, 33.356163024902344)
    group_input_002.location = (-44.16360855102539, -124.98461151123047)
    store_named_attribute.location = (203.86929321289062, 99.30680847167969)

    # Set dimensions
    group_input.width, group_input.height = 140.0, 100.0
    set_material.width, set_material.height = 140.0, 100.0
    random_value_004.width, random_value_004.height = 140.0, 100.0
    integer_004.width, integer_004.height = 140.0, 100.0
    group_input_001.width, group_input_001.height = 140.0, 100.0
    group_output.width, group_output.height = 140.0, 100.0
    group_input_002.width, group_input_002.height = 140.0, 100.0
    store_named_attribute.width, store_named_attribute.height = 140.0, 100.0

    # initialize assignproceduralmaterial links
    # group_input.Geometry -> set_material.Geometry
    assignproceduralmaterial.links.new(group_input.outputs[0], set_material.inputs[0])
    # group_input.material -> set_material.Material
    assignproceduralmaterial.links.new(group_input.outputs[2], set_material.inputs[2])
    # integer_004.Integer -> random_value_004.ID
    assignproceduralmaterial.links.new(
        integer_004.outputs[0], random_value_004.inputs[7]
    )
    # group_input_001.random_seed -> random_value_004.Seed
    assignproceduralmaterial.links.new(
        group_input_001.outputs[1], random_value_004.inputs[8]
    )
    # random_value_004.Value -> store_named_attribute.Value
    assignproceduralmaterial.links.new(
        random_value_004.outputs[1], store_named_attribute.inputs[4]
    )
    # set_material.Geometry -> store_named_attribute.Geometry
    assignproceduralmaterial.links.new(
        set_material.outputs[0], store_named_attribute.inputs[0]
    )
    # store_named_attribute.Geometry -> group_output.Geometry
    assignproceduralmaterial.links.new(
        store_named_attribute.outputs[0], group_output.inputs[0]
    )
    # group_input_002.material_randomness_name -> store_named_attribute.Name
    assignproceduralmaterial.links.new(
        group_input_002.outputs[3], store_named_attribute.inputs[2]
    )
    return assignproceduralmaterial


assignproceduralmaterial = assignproceduralmaterial_node_group()

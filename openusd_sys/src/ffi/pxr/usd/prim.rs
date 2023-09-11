use crate::{pxr, result::Result};
use cpp::cpp;

cpp! {{
    #include "openusd_sys/pxr.h"
}}

// //------------------------------------------------------------------------------
// cpp_class!(
//     pub unsafe struct Prim as "pxr::UsdPrim"
// );

impl pxr::UsdPrim {
    // pub fn get_references(&self) -> References {
    //     unsafe {
    //         cpp!([self as "const pxr::UsdPrim*"]
    //                     -> References as "const pxr::UsdReferences" {
    //             return self->GetReferences();
    //         })
    //     }
    // }

    // pub fn get_relationship(&self, rel_name: &tf::Token) -> Relationship {
    //     unsafe {
    //         cpp!([self as "const pxr::UsdPrim*",
    //             rel_name as "pxr::TfToken*"]
    //                     -> Relationship as "const pxr::UsdRelationship" {
    //             return self->GetRelationship(*rel_name);
    //         })
    //     }
    // }

    // pub fn has_attribute(&self, attr_name: &tf::Token) -> bool {
    //     unsafe {
    //         cpp!([self as "pxr::UsdPrim*",
    //             attr_name as "pxr::TfToken*"]
    //                     -> bool as "bool" {
    //             return self->HasAttribute(*attr_name);
    //         })
    //     }
    // }

    // pub fn has_relationship(&self, rel_name: &tf::Token) -> bool {
    //     unsafe {
    //         cpp!([self as "const pxr::UsdPrim*",
    //             rel_name as "pxr::TfToken*"]
    //                     -> bool as "bool" {
    //             return self->HasRelationship(*rel_name);
    //         })
    //     }
    // }

    // pub fn create_attribute(&self, desc: prim_desc::CreateAttribute) -> Attribute {
    //     let name = &desc.name;
    //     let type_name = &desc.type_name;

    //     unsafe {
    //         cpp!([self as "pxr::UsdPrim*",
    //               name as "pxr::TfToken*",
    //               type_name as "pxr::SdfValueTypeName*"]
    //                     -> Attribute as "pxr::UsdAttribute" {
    //             return self->CreateAttribute(*name, *type_name);
    //         })
    //     }
    // }

    // pub fn get_attribute(&self, attr_name: &tf::Token) -> Attribute {
    //     unsafe {
    //         cpp!([self as "pxr::UsdPrim*",
    //             attr_name as "pxr::TfToken*"]
    //                     -> Attribute as "pxr::UsdAttribute" {
    //             return self->GetAttribute(*attr_name);
    //         })
    //     }
    // }

    // pub fn get_attributes(&self) -> AttributeVector {
    //     let result = AttributeVector::new(); // This should be 'mut' but compiler incorrectly complains because it cant see the c++
    //     unsafe {
    //         cpp!([self as "pxr::UsdPrim*", result as "pxr::UsdAttributeVector*"] {
    //             *result = self->GetAttributes();
    //         })
    //     };
    //     result
    // }

    // pub fn get_name(&self) -> Result<pxr::TfToken> {
    //     unsafe {
    //         let token_ptr = cpp!([self as "const pxr::UsdPrim *"]
    //                     -> * const pxr::TfToken as "const pxr::TfToken *" {
    //             return &self->GetName();
    //         });

    //         token_ptr
    //             .as_ref()
    //             .ok_or(pxr::Error::UnableToDereferencePointer)
    //     }
    // }

    pub fn get_path(&self) -> pxr::SdfPath {
        unsafe {
            cpp!([self as "const pxr::UsdPrim *"]
                        -> pxr::SdfPath as "pxr::SdfPath" {
                return self->GetPath();
            })
        }
    }
}

crate::macros::impl_vector_element!(opaque, "pxrInternal_v0_23$UsdPrim", "UsdPrim", pxr::UsdPrim);

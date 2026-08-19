
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Goal() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_Goal__init(msg: *mut MoveRobotX_Goal) -> bool;
    fn maze_interfaces__action__MoveRobotX_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Goal>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Goal>);
    fn maze_interfaces__action__MoveRobotX_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Goal>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub distance: f64,

}



impl Default for MoveRobotX_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_Goal__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Goal() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Result() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_Result__init(msg: *mut MoveRobotX_Result) -> bool;
    fn maze_interfaces__action__MoveRobotX_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Result>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Result>);
    fn maze_interfaces__action__MoveRobotX_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Result>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for MoveRobotX_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_Result__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_Result where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Result() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_Feedback__init(msg: *mut MoveRobotX_Feedback) -> bool;
    fn maze_interfaces__action__MoveRobotX_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Feedback>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Feedback>);
    fn maze_interfaces__action__MoveRobotX_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_Feedback>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_Feedback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_distance: f64,

}



impl Default for MoveRobotX_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_Feedback__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_Feedback() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_FeedbackMessage__init(msg: *mut MoveRobotX_FeedbackMessage) -> bool;
    fn maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_FeedbackMessage>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_FeedbackMessage>);
    fn maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_FeedbackMessage>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::MoveRobotX_Feedback,

}



impl Default for MoveRobotX_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_FeedbackMessage() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Goal() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_Goal__init(msg: *mut RotateRobotYaw_Goal) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Goal>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Goal>);
    fn maze_interfaces__action__RotateRobotYaw_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Goal>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub yaw: f64,

}



impl Default for RotateRobotYaw_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_Goal__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Goal() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Result() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_Result__init(msg: *mut RotateRobotYaw_Result) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Result>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Result>);
    fn maze_interfaces__action__RotateRobotYaw_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Result>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for RotateRobotYaw_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_Result__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_Result where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Result() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_Feedback__init(msg: *mut RotateRobotYaw_Feedback) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Feedback>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Feedback>);
    fn maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_Feedback>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_Feedback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_yaw: f64,

}



impl Default for RotateRobotYaw_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_Feedback__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_Feedback() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_FeedbackMessage__init(msg: *mut RotateRobotYaw_FeedbackMessage) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_FeedbackMessage>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_FeedbackMessage>);
    fn maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_FeedbackMessage>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::RotateRobotYaw_Feedback,

}



impl Default for RotateRobotYaw_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_FeedbackMessage() }
  }
}




#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_SendGoal_Request__init(msg: *mut MoveRobotX_SendGoal_Request) -> bool;
    fn maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Request>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Request>);
    fn maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Request>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::MoveRobotX_Goal,

}



impl Default for MoveRobotX_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal_Request() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_SendGoal_Response__init(msg: *mut MoveRobotX_SendGoal_Response) -> bool;
    fn maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Response>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Response>);
    fn maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_SendGoal_Response>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for MoveRobotX_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal_Response() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_GetResult_Request__init(msg: *mut MoveRobotX_GetResult_Request) -> bool;
    fn maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Request>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Request>);
    fn maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Request>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for MoveRobotX_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult_Request() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__MoveRobotX_GetResult_Response__init(msg: *mut MoveRobotX_GetResult_Response) -> bool;
    fn maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Response>, size: usize) -> bool;
    fn maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Response>);
    fn maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveRobotX_GetResult_Response>) -> bool;
}

// Corresponds to maze_interfaces__action__MoveRobotX_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveRobotX_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::MoveRobotX_Result,

}



impl Default for MoveRobotX_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__MoveRobotX_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__MoveRobotX_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveRobotX_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__MoveRobotX_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveRobotX_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveRobotX_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/MoveRobotX_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult_Response() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Request__init(msg: *mut RotateRobotYaw_SendGoal_Request) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Request>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Request>);
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Request>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::RotateRobotYaw_Goal,

}



impl Default for RotateRobotYaw_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal_Request() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Response__init(msg: *mut RotateRobotYaw_SendGoal_Response) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Response>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Response>);
    fn maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_SendGoal_Response>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for RotateRobotYaw_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal_Response() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Request__init(msg: *mut RotateRobotYaw_GetResult_Request) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Request>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Request>);
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Request>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for RotateRobotYaw_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult_Request() }
  }
}


#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "maze_interfaces__rosidl_generator_c")]
extern "C" {
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Response__init(msg: *mut RotateRobotYaw_GetResult_Response) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Response>, size: usize) -> bool;
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Response>);
    fn maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RotateRobotYaw_GetResult_Response>) -> bool;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RotateRobotYaw_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::RotateRobotYaw_Result,

}



impl Default for RotateRobotYaw_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !maze_interfaces__action__RotateRobotYaw_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to maze_interfaces__action__RotateRobotYaw_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RotateRobotYaw_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { maze_interfaces__action__RotateRobotYaw_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RotateRobotYaw_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RotateRobotYaw_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "maze_interfaces/action/RotateRobotYaw_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult_Response() }
  }
}






#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to maze_interfaces__action__MoveRobotX_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct MoveRobotX_SendGoal;

impl rosidl_runtime_rs::Service for MoveRobotX_SendGoal {
    type Request = MoveRobotX_SendGoal_Request;
    type Response = MoveRobotX_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__MoveRobotX_SendGoal() }
    }
}




#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to maze_interfaces__action__MoveRobotX_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct MoveRobotX_GetResult;

impl rosidl_runtime_rs::Service for MoveRobotX_GetResult {
    type Request = MoveRobotX_GetResult_Request;
    type Response = MoveRobotX_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__MoveRobotX_GetResult() }
    }
}




#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct RotateRobotYaw_SendGoal;

impl rosidl_runtime_rs::Service for RotateRobotYaw_SendGoal {
    type Request = RotateRobotYaw_SendGoal_Request;
    type Response = RotateRobotYaw_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__RotateRobotYaw_SendGoal() }
    }
}




#[link(name = "maze_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to maze_interfaces__action__RotateRobotYaw_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct RotateRobotYaw_GetResult;

impl rosidl_runtime_rs::Service for RotateRobotYaw_GetResult {
    type Request = RotateRobotYaw_GetResult_Request;
    type Response = RotateRobotYaw_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__maze_interfaces__action__RotateRobotYaw_GetResult() }
    }
}



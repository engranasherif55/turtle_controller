// generated from rosidl_typesupport_c/resource/idl__type_support.cpp.em
// with input from maze_interfaces:srv/CheckDoor.idl
// generated code does not contain a copyright notice

#include "cstddef"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "maze_interfaces/srv/detail/check_door__struct.h"
#include "maze_interfaces/srv/detail/check_door__type_support.h"
#include "maze_interfaces/srv/detail/check_door__functions.h"
#include "rosidl_typesupport_c/identifier.h"
#include "rosidl_typesupport_c/message_type_support_dispatch.h"
#include "rosidl_typesupport_c/type_support_map.h"
#include "rosidl_typesupport_c/visibility_control.h"
#include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_c
{

typedef struct _CheckDoor_Request_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Request_type_support_ids_t;

static const _CheckDoor_Request_type_support_ids_t _CheckDoor_Request_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_c",  // ::rosidl_typesupport_fastrtps_c::typesupport_identifier,
    "rosidl_typesupport_introspection_c",  // ::rosidl_typesupport_introspection_c::typesupport_identifier,
  }
};

typedef struct _CheckDoor_Request_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _CheckDoor_Request_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _CheckDoor_Request_type_support_symbol_names_t _CheckDoor_Request_message_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, maze_interfaces, srv, CheckDoor_Request)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, maze_interfaces, srv, CheckDoor_Request)),
  }
};

typedef struct _CheckDoor_Request_type_support_data_t
{
  void * data[2];
} _CheckDoor_Request_type_support_data_t;

static _CheckDoor_Request_type_support_data_t _CheckDoor_Request_message_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _CheckDoor_Request_message_typesupport_map = {
  2,
  "maze_interfaces",
  &_CheckDoor_Request_message_typesupport_ids.typesupport_identifier[0],
  &_CheckDoor_Request_message_typesupport_symbol_names.symbol_name[0],
  &_CheckDoor_Request_message_typesupport_data.data[0],
};

static const rosidl_message_type_support_t CheckDoor_Request_message_type_support_handle = {
  rosidl_typesupport_c__typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Request_message_typesupport_map),
  rosidl_typesupport_c__get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Request__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Request__get_type_description,
  &maze_interfaces__srv__CheckDoor_Request__get_type_description_sources,
};

}  // namespace rosidl_typesupport_c

}  // namespace srv

}  // namespace maze_interfaces

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_c, maze_interfaces, srv, CheckDoor_Request)() {
  return &::maze_interfaces::srv::rosidl_typesupport_c::CheckDoor_Request_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif

// already included above
// #include "cstddef"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__type_support.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__functions.h"
// already included above
// #include "rosidl_typesupport_c/identifier.h"
// already included above
// #include "rosidl_typesupport_c/message_type_support_dispatch.h"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_c/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_c
{

typedef struct _CheckDoor_Response_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Response_type_support_ids_t;

static const _CheckDoor_Response_type_support_ids_t _CheckDoor_Response_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_c",  // ::rosidl_typesupport_fastrtps_c::typesupport_identifier,
    "rosidl_typesupport_introspection_c",  // ::rosidl_typesupport_introspection_c::typesupport_identifier,
  }
};

typedef struct _CheckDoor_Response_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _CheckDoor_Response_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _CheckDoor_Response_type_support_symbol_names_t _CheckDoor_Response_message_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, maze_interfaces, srv, CheckDoor_Response)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, maze_interfaces, srv, CheckDoor_Response)),
  }
};

typedef struct _CheckDoor_Response_type_support_data_t
{
  void * data[2];
} _CheckDoor_Response_type_support_data_t;

static _CheckDoor_Response_type_support_data_t _CheckDoor_Response_message_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _CheckDoor_Response_message_typesupport_map = {
  2,
  "maze_interfaces",
  &_CheckDoor_Response_message_typesupport_ids.typesupport_identifier[0],
  &_CheckDoor_Response_message_typesupport_symbol_names.symbol_name[0],
  &_CheckDoor_Response_message_typesupport_data.data[0],
};

static const rosidl_message_type_support_t CheckDoor_Response_message_type_support_handle = {
  rosidl_typesupport_c__typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Response_message_typesupport_map),
  rosidl_typesupport_c__get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Response__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Response__get_type_description,
  &maze_interfaces__srv__CheckDoor_Response__get_type_description_sources,
};

}  // namespace rosidl_typesupport_c

}  // namespace srv

}  // namespace maze_interfaces

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_c, maze_interfaces, srv, CheckDoor_Response)() {
  return &::maze_interfaces::srv::rosidl_typesupport_c::CheckDoor_Response_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif

// already included above
// #include "cstddef"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__type_support.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__functions.h"
// already included above
// #include "rosidl_typesupport_c/identifier.h"
// already included above
// #include "rosidl_typesupport_c/message_type_support_dispatch.h"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_c/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_c
{

typedef struct _CheckDoor_Event_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Event_type_support_ids_t;

static const _CheckDoor_Event_type_support_ids_t _CheckDoor_Event_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_c",  // ::rosidl_typesupport_fastrtps_c::typesupport_identifier,
    "rosidl_typesupport_introspection_c",  // ::rosidl_typesupport_introspection_c::typesupport_identifier,
  }
};

typedef struct _CheckDoor_Event_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _CheckDoor_Event_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _CheckDoor_Event_type_support_symbol_names_t _CheckDoor_Event_message_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, maze_interfaces, srv, CheckDoor_Event)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, maze_interfaces, srv, CheckDoor_Event)),
  }
};

typedef struct _CheckDoor_Event_type_support_data_t
{
  void * data[2];
} _CheckDoor_Event_type_support_data_t;

static _CheckDoor_Event_type_support_data_t _CheckDoor_Event_message_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _CheckDoor_Event_message_typesupport_map = {
  2,
  "maze_interfaces",
  &_CheckDoor_Event_message_typesupport_ids.typesupport_identifier[0],
  &_CheckDoor_Event_message_typesupport_symbol_names.symbol_name[0],
  &_CheckDoor_Event_message_typesupport_data.data[0],
};

static const rosidl_message_type_support_t CheckDoor_Event_message_type_support_handle = {
  rosidl_typesupport_c__typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Event_message_typesupport_map),
  rosidl_typesupport_c__get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Event__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Event__get_type_description,
  &maze_interfaces__srv__CheckDoor_Event__get_type_description_sources,
};

}  // namespace rosidl_typesupport_c

}  // namespace srv

}  // namespace maze_interfaces

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_c, maze_interfaces, srv, CheckDoor_Event)() {
  return &::maze_interfaces::srv::rosidl_typesupport_c::CheckDoor_Event_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif

// already included above
// #include "cstddef"
#include "rosidl_runtime_c/service_type_support_struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__type_support.h"
// already included above
// #include "rosidl_typesupport_c/identifier.h"
#include "rosidl_typesupport_c/service_type_support_dispatch.h"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"
#include "service_msgs/msg/service_event_info.h"
#include "builtin_interfaces/msg/time.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_c
{
typedef struct _CheckDoor_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_type_support_ids_t;

static const _CheckDoor_type_support_ids_t _CheckDoor_service_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_c",  // ::rosidl_typesupport_fastrtps_c::typesupport_identifier,
    "rosidl_typesupport_introspection_c",  // ::rosidl_typesupport_introspection_c::typesupport_identifier,
  }
};

typedef struct _CheckDoor_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _CheckDoor_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _CheckDoor_type_support_symbol_names_t _CheckDoor_service_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, maze_interfaces, srv, CheckDoor)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_c, maze_interfaces, srv, CheckDoor)),
  }
};

typedef struct _CheckDoor_type_support_data_t
{
  void * data[2];
} _CheckDoor_type_support_data_t;

static _CheckDoor_type_support_data_t _CheckDoor_service_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _CheckDoor_service_typesupport_map = {
  2,
  "maze_interfaces",
  &_CheckDoor_service_typesupport_ids.typesupport_identifier[0],
  &_CheckDoor_service_typesupport_symbol_names.symbol_name[0],
  &_CheckDoor_service_typesupport_data.data[0],
};

static const rosidl_service_type_support_t CheckDoor_service_type_support_handle = {
  rosidl_typesupport_c__typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_service_typesupport_map),
  rosidl_typesupport_c__get_service_typesupport_handle_function,
  &CheckDoor_Request_message_type_support_handle,
  &CheckDoor_Response_message_type_support_handle,
  &CheckDoor_Event_message_type_support_handle,
  ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_CREATE_EVENT_MESSAGE_SYMBOL_NAME(
    rosidl_typesupport_c,
    maze_interfaces,
    srv,
    CheckDoor
  ),
  ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_DESTROY_EVENT_MESSAGE_SYMBOL_NAME(
    rosidl_typesupport_c,
    maze_interfaces,
    srv,
    CheckDoor
  ),
  &maze_interfaces__srv__CheckDoor__get_type_hash,
  &maze_interfaces__srv__CheckDoor__get_type_description,
  &maze_interfaces__srv__CheckDoor__get_type_description_sources,
};

}  // namespace rosidl_typesupport_c

}  // namespace srv

}  // namespace maze_interfaces

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_c, maze_interfaces, srv, CheckDoor)() {
  return &::maze_interfaces::srv::rosidl_typesupport_c::CheckDoor_service_type_support_handle;
}

#ifdef __cplusplus
}
#endif

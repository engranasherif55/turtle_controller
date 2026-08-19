// generated from rosidl_typesupport_cpp/resource/idl__type_support.cpp.em
// with input from maze_interfaces:srv/CheckDoor.idl
// generated code does not contain a copyright notice

#include "cstddef"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "maze_interfaces/srv/detail/check_door__functions.h"
#include "maze_interfaces/srv/detail/check_door__struct.hpp"
#include "rosidl_typesupport_cpp/identifier.hpp"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_c/type_support_map.h"
#include "rosidl_typesupport_cpp/message_type_support_dispatch.hpp"
#include "rosidl_typesupport_cpp/visibility_control.h"
#include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _CheckDoor_Request_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Request_type_support_ids_t;

static const _CheckDoor_Request_type_support_ids_t _CheckDoor_Request_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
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
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, maze_interfaces, srv, CheckDoor_Request)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, maze_interfaces, srv, CheckDoor_Request)),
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
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Request_message_typesupport_map),
  ::rosidl_typesupport_cpp::get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Request__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Request__get_type_description,
  &maze_interfaces__srv__CheckDoor_Request__get_type_description_sources,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Request>()
{
  return &::maze_interfaces::srv::rosidl_typesupport_cpp::CheckDoor_Request_message_type_support_handle;
}

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_cpp, maze_interfaces, srv, CheckDoor_Request)() {
  return get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Request>();
}

#ifdef __cplusplus
}
#endif
}  // namespace rosidl_typesupport_cpp

// already included above
// #include "cstddef"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__functions.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__struct.hpp"
// already included above
// #include "rosidl_typesupport_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support.hpp"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support_dispatch.hpp"
// already included above
// #include "rosidl_typesupport_cpp/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _CheckDoor_Response_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Response_type_support_ids_t;

static const _CheckDoor_Response_type_support_ids_t _CheckDoor_Response_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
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
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, maze_interfaces, srv, CheckDoor_Response)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, maze_interfaces, srv, CheckDoor_Response)),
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
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Response_message_typesupport_map),
  ::rosidl_typesupport_cpp::get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Response__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Response__get_type_description,
  &maze_interfaces__srv__CheckDoor_Response__get_type_description_sources,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Response>()
{
  return &::maze_interfaces::srv::rosidl_typesupport_cpp::CheckDoor_Response_message_type_support_handle;
}

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_cpp, maze_interfaces, srv, CheckDoor_Response)() {
  return get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Response>();
}

#ifdef __cplusplus
}
#endif
}  // namespace rosidl_typesupport_cpp

// already included above
// #include "cstddef"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__functions.h"
// already included above
// #include "maze_interfaces/srv/detail/check_door__struct.hpp"
// already included above
// #include "rosidl_typesupport_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support.hpp"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support_dispatch.hpp"
// already included above
// #include "rosidl_typesupport_cpp/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _CheckDoor_Event_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_Event_type_support_ids_t;

static const _CheckDoor_Event_type_support_ids_t _CheckDoor_Event_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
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
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, maze_interfaces, srv, CheckDoor_Event)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, maze_interfaces, srv, CheckDoor_Event)),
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
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_Event_message_typesupport_map),
  ::rosidl_typesupport_cpp::get_message_typesupport_handle_function,
  &maze_interfaces__srv__CheckDoor_Event__get_type_hash,
  &maze_interfaces__srv__CheckDoor_Event__get_type_description,
  &maze_interfaces__srv__CheckDoor_Event__get_type_description_sources,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Event>()
{
  return &::maze_interfaces::srv::rosidl_typesupport_cpp::CheckDoor_Event_message_type_support_handle;
}

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_cpp, maze_interfaces, srv, CheckDoor_Event)() {
  return get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Event>();
}

#ifdef __cplusplus
}
#endif
}  // namespace rosidl_typesupport_cpp

// already included above
// #include "cstddef"
#include "rosidl_runtime_c/service_type_support_struct.h"
#include "rosidl_typesupport_cpp/service_type_support.hpp"
// already included above
// #include "maze_interfaces/srv/detail/check_door__struct.hpp"
// already included above
// #include "rosidl_typesupport_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
#include "rosidl_typesupport_cpp/service_type_support_dispatch.hpp"
// already included above
// #include "rosidl_typesupport_cpp/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace maze_interfaces
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _CheckDoor_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _CheckDoor_type_support_ids_t;

static const _CheckDoor_type_support_ids_t _CheckDoor_service_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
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
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, maze_interfaces, srv, CheckDoor)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, maze_interfaces, srv, CheckDoor)),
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
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_CheckDoor_service_typesupport_map),
  ::rosidl_typesupport_cpp::get_service_typesupport_handle_function,
  ::rosidl_typesupport_cpp::get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Request>(),
  ::rosidl_typesupport_cpp::get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Response>(),
  ::rosidl_typesupport_cpp::get_message_type_support_handle<maze_interfaces::srv::CheckDoor_Event>(),
  &::rosidl_typesupport_cpp::service_create_event_message<maze_interfaces::srv::CheckDoor>,
  &::rosidl_typesupport_cpp::service_destroy_event_message<maze_interfaces::srv::CheckDoor>,
  &maze_interfaces__srv__CheckDoor__get_type_hash,
  &maze_interfaces__srv__CheckDoor__get_type_description,
  &maze_interfaces__srv__CheckDoor__get_type_description_sources,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_service_type_support_t *
get_service_type_support_handle<maze_interfaces::srv::CheckDoor>()
{
  return &::maze_interfaces::srv::rosidl_typesupport_cpp::CheckDoor_service_type_support_handle;
}

}  // namespace rosidl_typesupport_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_cpp, maze_interfaces, srv, CheckDoor)() {
  return ::rosidl_typesupport_cpp::get_service_type_support_handle<maze_interfaces::srv::CheckDoor>();
}

#ifdef __cplusplus
}
#endif

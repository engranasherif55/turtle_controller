// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from maze_interfaces:srv/CheckDoor.idl
// generated code does not contain a copyright notice

// IWYU pragma: private, include "maze_interfaces/srv/check_door.hpp"


#ifndef MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__TRAITS_HPP_
#define MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "maze_interfaces/srv/detail/check_door__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace maze_interfaces
{

namespace srv
{

inline void to_flow_style_yaml(
  const CheckDoor_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: door_name
  {
    out << "door_name: ";
    rosidl_generator_traits::value_to_yaml(msg.door_name, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const CheckDoor_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: door_name
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "door_name: ";
    rosidl_generator_traits::value_to_yaml(msg.door_name, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const CheckDoor_Request & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_generator_traits
{

[[deprecated("use maze_interfaces::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const maze_interfaces::srv::CheckDoor_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  maze_interfaces::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use maze_interfaces::srv::to_yaml() instead")]]
inline std::string to_yaml(const maze_interfaces::srv::CheckDoor_Request & msg)
{
  return maze_interfaces::srv::to_yaml(msg);
}

template<>
inline const char * data_type<maze_interfaces::srv::CheckDoor_Request>()
{
  return "maze_interfaces::srv::CheckDoor_Request";
}

template<>
inline const char * name<maze_interfaces::srv::CheckDoor_Request>()
{
  return "maze_interfaces/srv/CheckDoor_Request";
}

template<>
struct has_fixed_size<maze_interfaces::srv::CheckDoor_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<maze_interfaces::srv::CheckDoor_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<maze_interfaces::srv::CheckDoor_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace maze_interfaces
{

namespace srv
{

inline void to_flow_style_yaml(
  const CheckDoor_Response & msg,
  std::ostream & out)
{
  out << "{";
  // member: is_open
  {
    out << "is_open: ";
    rosidl_generator_traits::value_to_yaml(msg.is_open, out);
    out << ", ";
  }

  // member: message
  {
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const CheckDoor_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: is_open
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "is_open: ";
    rosidl_generator_traits::value_to_yaml(msg.is_open, out);
    out << "\n";
  }

  // member: message
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const CheckDoor_Response & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_generator_traits
{

[[deprecated("use maze_interfaces::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const maze_interfaces::srv::CheckDoor_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  maze_interfaces::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use maze_interfaces::srv::to_yaml() instead")]]
inline std::string to_yaml(const maze_interfaces::srv::CheckDoor_Response & msg)
{
  return maze_interfaces::srv::to_yaml(msg);
}

template<>
inline const char * data_type<maze_interfaces::srv::CheckDoor_Response>()
{
  return "maze_interfaces::srv::CheckDoor_Response";
}

template<>
inline const char * name<maze_interfaces::srv::CheckDoor_Response>()
{
  return "maze_interfaces/srv/CheckDoor_Response";
}

template<>
struct has_fixed_size<maze_interfaces::srv::CheckDoor_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<maze_interfaces::srv::CheckDoor_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<maze_interfaces::srv::CheckDoor_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

// Include directives for member types
// Member 'info'
#include "service_msgs/msg/detail/service_event_info__traits.hpp"

namespace maze_interfaces
{

namespace srv
{

inline void to_flow_style_yaml(
  const CheckDoor_Event & msg,
  std::ostream & out)
{
  out << "{";
  // member: info
  {
    out << "info: ";
    to_flow_style_yaml(msg.info, out);
    out << ", ";
  }

  // member: request
  {
    if (msg.request.size() == 0) {
      out << "request: []";
    } else {
      out << "request: [";
      size_t pending_items = msg.request.size();
      for (auto item : msg.request) {
        to_flow_style_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: response
  {
    if (msg.response.size() == 0) {
      out << "response: []";
    } else {
      out << "response: [";
      size_t pending_items = msg.response.size();
      for (auto item : msg.response) {
        to_flow_style_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const CheckDoor_Event & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: info
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "info:\n";
    to_block_style_yaml(msg.info, out, indentation + 2);
  }

  // member: request
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.request.size() == 0) {
      out << "request: []\n";
    } else {
      out << "request:\n";
      for (auto item : msg.request) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "-\n";
        to_block_style_yaml(item, out, indentation + 2);
      }
    }
  }

  // member: response
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.response.size() == 0) {
      out << "response: []\n";
    } else {
      out << "response:\n";
      for (auto item : msg.response) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "-\n";
        to_block_style_yaml(item, out, indentation + 2);
      }
    }
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const CheckDoor_Event & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace maze_interfaces

namespace rosidl_generator_traits
{

[[deprecated("use maze_interfaces::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const maze_interfaces::srv::CheckDoor_Event & msg,
  std::ostream & out, size_t indentation = 0)
{
  maze_interfaces::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use maze_interfaces::srv::to_yaml() instead")]]
inline std::string to_yaml(const maze_interfaces::srv::CheckDoor_Event & msg)
{
  return maze_interfaces::srv::to_yaml(msg);
}

template<>
inline const char * data_type<maze_interfaces::srv::CheckDoor_Event>()
{
  return "maze_interfaces::srv::CheckDoor_Event";
}

template<>
inline const char * name<maze_interfaces::srv::CheckDoor_Event>()
{
  return "maze_interfaces/srv/CheckDoor_Event";
}

template<>
struct has_fixed_size<maze_interfaces::srv::CheckDoor_Event>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<maze_interfaces::srv::CheckDoor_Event>
  : std::integral_constant<bool, has_bounded_size<maze_interfaces::srv::CheckDoor_Request>::value && has_bounded_size<maze_interfaces::srv::CheckDoor_Response>::value && has_bounded_size<service_msgs::msg::ServiceEventInfo>::value> {};

template<>
struct is_message<maze_interfaces::srv::CheckDoor_Event>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<maze_interfaces::srv::CheckDoor>()
{
  return "maze_interfaces::srv::CheckDoor";
}

template<>
inline const char * name<maze_interfaces::srv::CheckDoor>()
{
  return "maze_interfaces/srv/CheckDoor";
}

template<>
struct has_fixed_size<maze_interfaces::srv::CheckDoor>
  : std::integral_constant<
    bool,
    has_fixed_size<maze_interfaces::srv::CheckDoor_Request>::value &&
    has_fixed_size<maze_interfaces::srv::CheckDoor_Response>::value
  >
{
};

template<>
struct has_bounded_size<maze_interfaces::srv::CheckDoor>
  : std::integral_constant<
    bool,
    has_bounded_size<maze_interfaces::srv::CheckDoor_Request>::value &&
    has_bounded_size<maze_interfaces::srv::CheckDoor_Response>::value
  >
{
};

template<>
struct is_service<maze_interfaces::srv::CheckDoor>
  : std::true_type
{
};

template<>
struct is_service_request<maze_interfaces::srv::CheckDoor_Request>
  : std::true_type
{
};

template<>
struct is_service_response<maze_interfaces::srv::CheckDoor_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__TRAITS_HPP_

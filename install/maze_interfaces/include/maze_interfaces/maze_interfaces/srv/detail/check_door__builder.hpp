// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from maze_interfaces:srv/CheckDoor.idl
// generated code does not contain a copyright notice

// IWYU pragma: private, include "maze_interfaces/srv/check_door.hpp"


#ifndef MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__BUILDER_HPP_
#define MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "maze_interfaces/srv/detail/check_door__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace maze_interfaces
{

namespace srv
{

namespace builder
{

class Init_CheckDoor_Request_door_name
{
public:
  Init_CheckDoor_Request_door_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::maze_interfaces::srv::CheckDoor_Request door_name(::maze_interfaces::srv::CheckDoor_Request::_door_name_type arg)
  {
    msg_.door_name = std::move(arg);
    return std::move(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::maze_interfaces::srv::CheckDoor_Request>()
{
  return maze_interfaces::srv::builder::Init_CheckDoor_Request_door_name();
}

}  // namespace maze_interfaces


namespace maze_interfaces
{

namespace srv
{

namespace builder
{

class Init_CheckDoor_Response_message
{
public:
  explicit Init_CheckDoor_Response_message(::maze_interfaces::srv::CheckDoor_Response & msg)
  : msg_(msg)
  {}
  ::maze_interfaces::srv::CheckDoor_Response message(::maze_interfaces::srv::CheckDoor_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Response msg_;
};

class Init_CheckDoor_Response_is_open
{
public:
  Init_CheckDoor_Response_is_open()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CheckDoor_Response_message is_open(::maze_interfaces::srv::CheckDoor_Response::_is_open_type arg)
  {
    msg_.is_open = std::move(arg);
    return Init_CheckDoor_Response_message(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::maze_interfaces::srv::CheckDoor_Response>()
{
  return maze_interfaces::srv::builder::Init_CheckDoor_Response_is_open();
}

}  // namespace maze_interfaces


namespace maze_interfaces
{

namespace srv
{

namespace builder
{

class Init_CheckDoor_Event_response
{
public:
  explicit Init_CheckDoor_Event_response(::maze_interfaces::srv::CheckDoor_Event & msg)
  : msg_(msg)
  {}
  ::maze_interfaces::srv::CheckDoor_Event response(::maze_interfaces::srv::CheckDoor_Event::_response_type arg)
  {
    msg_.response = std::move(arg);
    return std::move(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Event msg_;
};

class Init_CheckDoor_Event_request
{
public:
  explicit Init_CheckDoor_Event_request(::maze_interfaces::srv::CheckDoor_Event & msg)
  : msg_(msg)
  {}
  Init_CheckDoor_Event_response request(::maze_interfaces::srv::CheckDoor_Event::_request_type arg)
  {
    msg_.request = std::move(arg);
    return Init_CheckDoor_Event_response(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Event msg_;
};

class Init_CheckDoor_Event_info
{
public:
  Init_CheckDoor_Event_info()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CheckDoor_Event_request info(::maze_interfaces::srv::CheckDoor_Event::_info_type arg)
  {
    msg_.info = std::move(arg);
    return Init_CheckDoor_Event_request(msg_);
  }

private:
  ::maze_interfaces::srv::CheckDoor_Event msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::maze_interfaces::srv::CheckDoor_Event>()
{
  return maze_interfaces::srv::builder::Init_CheckDoor_Event_info();
}

}  // namespace maze_interfaces

#endif  // MAZE_INTERFACES__SRV__DETAIL__CHECK_DOOR__BUILDER_HPP_

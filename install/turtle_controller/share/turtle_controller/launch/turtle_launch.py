from launch import LaunchDescription
from launch_ros.actions import Node

def generate_launch_description():
    return LaunchDescription([
        Node(
            package='turtlesim',
            executable='turtlesim_node',
            name='sim'
        ),
        Node(
            package='turtle_controller',
            executable='controller_node',
            name='controller',
            parameters=[{
                'cmd_vel_topic': '/turtle1/cmd_vel',
                'color_topic': '/turtle1/color_sensor',
                'dominant_color_topic': '/dominant_color'
            }]
        )
    ])
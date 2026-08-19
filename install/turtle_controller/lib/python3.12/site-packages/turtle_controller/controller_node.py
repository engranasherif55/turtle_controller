import sys
import termios
import tty
import rclpy
from rclpy.node import Node
from geometry_msgs.msg import Twist
from turtlesim.msg import Color
from std_msgs.msg import String

class TurtleController(Node):
    def __init__(self):
        super().__init__('turtle_controller')
        
        self.declare_parameter('cmd_vel_topic', '/turtle1/cmd_vel')
        self.declare_parameter('color_topic', '/turtle1/color_sensor')
        self.declare_parameter('dominant_color_topic', '/dominant_color')

        cmd_vel_topic = self.get_parameter('cmd_vel_topic').get_parameter_value().string_value
        color_topic = self.get_parameter('color_topic').get_parameter_value().string_value
        dominant_color_topic = self.get_parameter('dominant_color_topic').get_parameter_value().string_value
        
        self.publisher_vel = self.create_publisher(Twist, cmd_vel_topic, 10)
        self.publisher_dominant = self.create_publisher(String, dominant_color_topic, 10)
        self.subscription_color = self.create_subscription(Color, color_topic, self.color_callback, 10)

        self.timer = self.create_timer(0.1, self.keyboard_loop)
        
        self.get_logger().info('Turtle Controller Node has been started.')

    def color_callback(self, msg):
        r, g, b = msg.r, msg.g, msg.b
        
        if r > g and r > b:
            major = "Red"
        elif g > r and g > b:
            major = "Green"
        elif b > r and b > g:
            major = "Blue"
        else:
            major = "Mixed/Unknown"

        self.get_logger().info(f'Current Major Color: {major} (R:{r}, G:{g}, B:{b})')

        color_msg = String()
        color_msg.data = major
        self.publisher_dominant.publish(color_msg)

    def keyboard_loop(self):
        twist = Twist()
        key = self.get_key()
        
        if key == 'w':
            twist.linear.x = 2.0
            twist.angular.z = 0.0
        elif key == 's':
            twist.linear.x = -2.0
            twist.angular.z = 0.0
        elif key == 'a':
            twist.linear.x = 0.0
            twist.angular.z = 2.0
        elif key == 'd':
            twist.linear.x = 0.0
            twist.angular.z = -2.0
        else:
            twist.linear.x = 0.0
            twist.angular.z = 0.0
            
        self.publisher_vel.publish(twist)

    def get_key(self):
        settings = termios.tcgetattr(sys.stdin)
        try:
            tty.setraw(sys.stdin.fileno())
            ch = sys.stdin.read(1)
        except Exception:
            ch = ''
        finally:
            termios.tcsetattr(sys.stdin, termios.TCSADRAIN, settings)
        return ch

def main(args=None):
    rclpy.init(args=args)
    node = TurtleController()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()

if __name__ == '__main__':
    main()
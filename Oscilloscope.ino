const int analogPin = A3; // Potentiometer wiper connected to analog pin A3
const int ledPin = A2;

void setup() {
  Serial.begin(9600); // Initialize serial communication
  pinMode(ledPin, OUTPUT);
  pinMode(analogPin, INPUT);
}

void loop() {
  int rawValue = analogRead(analogPin); // Read the analog input
  int mappedRawValue = map(rawValue, 0, 1023, 0, 255);

  //Writing the raw analog input FROM the Arduino to the serial port
  Serial.write(mappedRawValue);
  analogWrite(ledPin, mappedRawValue);
}
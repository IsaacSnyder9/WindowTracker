I've made this about a month ago and haven't uploaded it and I thought I should.

This is supposed to run as a daemon and it counts the time that you are running a window (X11 only) in json and uploades that time the next day to google caLendar.

In the keys.json you would have to add your own client_id, project_id and client_secret from the google cloud console.

The way this works is that it creates a separate thread to listen for changes, once a change occures it updates the state and times of the windows. 

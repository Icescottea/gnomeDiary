use gtk4::prelude::*;
use gtk4::{Button, Label, Box as GtkBox, ListBox, Window, TextView};
use libadwaita::{Application as AdwApplication, ApplicationWindow as AdwApplicationWindow, HeaderBar};
use libadwaita::prelude::*;
use glib::ExitCode;

fn main() -> ExitCode {
    // Create a new application
    let app = AdwApplication::builder()
        .application_id("org.example.Diary")
        .build();

    app.connect_activate(|app| {
        // Create the main window
        let window = AdwApplicationWindow::builder()
            .application(app)
            .title("Diary App")
            .default_width(600)
            .default_height(400)
            .build();

        // Create a header bar with a title
        let header = HeaderBar::builder()
            .title_widget(&Label::new(Some("Diary")))
            .build();

        // Create a sidebar for entries
        let sidebar = ListBox::new();
        sidebar.set_selection_mode(gtk4::SelectionMode::None);
        sidebar.set_margin_top(10);
        sidebar.set_margin_bottom(10);
        sidebar.set_margin_start(10);
        sidebar.set_margin_end(10);

        // Create a main box to hold the sidebar and content
        let main_box = GtkBox::new(gtk4::Orientation::Horizontal, 10);

        // Create an "Add" button
        let add_button = Button::with_label("Add Entry");
        add_button.connect_clicked(|_| {
            // Open a new window for adding an entry
            let entry_window = Window::builder()
                .title("New Entry")
                .default_width(400)
                .default_height(300)
                .build();

            let entry_box = GtkBox::new(gtk4::Orientation::Vertical, 10);
            let entry_label = Label::new(Some("Enter your diary entry:"));
            let entry_text = TextView::new();
            let save_button = Button::with_label("Save");

            // Clone `entry_window` and `entry_text` for the closure
            let entry_window_clone = entry_window.clone();
            let entry_text_clone = entry_text.clone();

            save_button.connect_clicked(move |_| {
                let buffer = entry_text_clone.buffer();
                let start = buffer.start_iter();
                let end = buffer.end_iter();
                let text = buffer.text(&start, &end, false).to_string();

                // For now, just print the text (we'll save it later)
                println!("Saved entry: {}", text);

                // Close the window
                entry_window_clone.close();
            });

            entry_box.append(&entry_label);
            entry_box.append(&entry_text);
            entry_box.append(&save_button);
            entry_window.set_child(Some(&entry_box));
            entry_window.show();
        });

        // Add the sidebar and a placeholder for content
        main_box.append(&sidebar);
        main_box.append(&GtkBox::new(gtk4::Orientation::Vertical, 10));

        // Create a vertical box to hold the header and main content
        let content = GtkBox::new(gtk4::Orientation::Vertical, 0);
        content.append(&header);
        content.append(&add_button);
        content.append(&main_box);

        window.set_content(Some(&content));
        window.show();
    });

    // Run the application
    app.run()
}

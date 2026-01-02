use yew::Classes;
use stylist::style;

pub fn container_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: container_style;
            max-width: 600px;
            margin: 50px auto;
            font-family: Arial, sans-serif;
        "#
    ).unwrap())
}

pub fn title_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: title_style;
            color: #333;
        "#
    ).unwrap())
}

pub fn input_container_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: input_container_style;
            display: flex;
            gap: 10px;
            margin: 20px 0;
        "#
    ).unwrap())
}

pub fn input_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: input_style;
            flex: 1;
            padding: 10px;
            font-size: 16px;
            border: 1px solid #ddd;
            border-radius: 4px;
        "#
    ).unwrap())
}

pub fn button_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: button_style;
            padding: 10px 20px;
            font-size: 16px;
            background: #007bff;
            color: white;
            border: none;
            border-radius: 4px;
            cursor: pointer;
        "#
    ).unwrap())
}

pub fn list_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: list_style;
            list-style: none;
            padding: 0;
        "#
    ).unwrap())
}

pub fn item_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: item_style;
            padding: 12px;
            margin: 8px 0;
            background: #f8f9fa;
            border-radius: 4px;
            cursor: pointer;
            transition: background 0.2s;

            &:hover {
                background: #e9ecef;
            }
        "#
    ).unwrap())
}

pub fn item_completed_style() -> Classes {
    Classes::from(style!(
        r#"
            rs-class-name: item_completed_style;
            text-decoration: line-through;
            color: #6c757d;
            opacity: 0.7;
        "#
    ).unwrap())
}
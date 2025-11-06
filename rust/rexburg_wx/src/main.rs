use polars::prelude::*;
use plotly::{Scatter, Plot};
use plotly::layout::{Layout, Axis};
use plotly::common::{Mode, Marker,};

fn analyze() -> Result<(), PolarsError> {
    // Load dataset
    let mut df = CsvReadOptions::default()
        .with_has_header(true)
        .with_parse_options(CsvParseOptions::default().with_try_parse_dates(true))
        .try_into_reader_with_file_path(Some("rexburg_wx.csv".into()))?
        .finish()?;

    println!("{df}");

    // Obtain the desired columns
    df = df.lazy().select([
                col("DATE").dt().year().alias("YEAR"),
                col("DATE").dt().month().alias("MONTH"),
                col("TMIN").cast(DataType::Float64),
                col("TMIN_ATTRIBUTES"),
                col("TMAX").cast(DataType::Float64),
                col("TMAX_ATTRIBUTES"),
            ]
        ).collect()?;

    println!("{df}");

    // Cleanup the data
    df = df.lazy().filter(
            col("TMIN_ATTRIBUTES").str().contains(lit("[GDMNST]"), false).not() 
            .and(col("TMAX_ATTRIBUTES").str().contains(lit("[GDMNST]"), false).not())
            .and(col("YEAR").is_in(lit(Series::new(PlSmallStr::EMPTY, [1998i32, 2013, 2014])), true).not())
        ).collect()?;

    println!("{df}");

    // Get Year Statistics
    
    let temp_agg = [
                col("TMAX").mean().alias("TMAX_AVG"),
                col("TMIN").mean().alias("TMIN_AVG"),
                col("TMAX").max(),
                col("TMIN").min(),
            ];

    let df_year = df.clone().lazy()
        .group_by([col("YEAR")])
        .agg(&temp_agg)
        .sort(["YEAR"], SortMultipleOptions::default())
        .collect()?;

    println!("{df_year}");

    // Get Year Statistics
    let df_month = df.clone().lazy()
        .group_by([col("MONTH")])
        .agg(&temp_agg)
        .sort(["MONTH"], SortMultipleOptions::default())
        .collect()?;

    println!("{df_month}");

    // Generate Year Statistics Graph
    let mut plot_year = Plot::new();
    let lines = [
        ("Max Temp", "red", "TMAX"),
        ("Avg Max Temp", "magenta", "TMAX_AVG"),
        ("Avg Min Temp", "cyan", "TMIN_AVG"),
        ("Min Temp", "blue", "TMIN"),
    ];
    for line in lines {
        plot_year.add_trace(Scatter::new(
                df_year.column("YEAR")?.i32()?.into_no_null_iter().collect(),
                df_year.column(line.2)?.f64()?.into_no_null_iter().collect()
            )
            .name(line.0)
            .mode(Mode::LinesMarkers)
            .marker(Marker::new().color(line.1)));
    }
    plot_year.set_layout(Layout::new()
        .x_axis(Axis::new().title("Year"))
        .y_axis(Axis::new().title("Temperature"))
        .title("Temperature by Year")
    );
    plot_year.write_html("year_temp_plot.html");

    // Generate Year Statistics Graph
    let mut plot_month = Plot::new();
    for line in lines {
        plot_month.add_trace(Scatter::new(
                df_month.column("MONTH")?.i8()?.into_no_null_iter().collect(),
                df_month.column(line.2)?.f64()?.into_no_null_iter().collect()
            )
            .name(line.0)
            .mode(Mode::LinesMarkers)
            .marker(Marker::new().color(line.1)));
    }
    plot_month.set_layout(Layout::new()
        .x_axis(Axis::new()
            .title("Month")
            .range(vec![1.0, 12.0])
            .tick0(1.0)
            .dtick(1.0)
            .show_grid(true))
        .y_axis(Axis::new().title("Temperature"))
        .title("Temperature by Month")
    );
    plot_month.write_html("month_temp_plot.html");

    Ok(())
}

fn main() {
    analyze().expect("Error received");
}

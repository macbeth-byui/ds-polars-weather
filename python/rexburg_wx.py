import polars as pl
import plotly.graph_objects as go

# Load dataset
df = pl.read_csv("rexburg_wx.csv", try_parse_dates=True)

# Obtain the desired columns
df = df.select(
    pl.col("DATE").dt.year().alias("YEAR"),
    pl.col("DATE").dt.month().alias("MONTH"),
    pl.col("TMIN"),
    pl.col("TMIN_ATTRIBUTES"),
    pl.col("TMAX"),
    pl.col("TMAX_ATTRIBUTES"),
)

# Cleanup the Data
df = df.filter(
    ~pl.col("TMIN_ATTRIBUTES").str.contains(r"[GDMNST]"),
    ~pl.col("TMAX_ATTRIBUTES").str.contains(r"[GDMNST]"),
    ~pl.col("YEAR").is_in([1998, 2013, 2014]),
)

# Get Year Statistics
df_year = df.with_columns(
).group_by(
    pl.col("YEAR"),
).agg(
    pl.col("TMAX").mean().round(2).alias("TMAX-AVG"),
    pl.col("TMIN").mean().round(2).alias("TMIN-AVG"),
    pl.col("TMAX").max(),
    pl.col("TMIN").min(),
).sort(
    "YEAR",
)

# Get Month Statistics
df_month = df.with_columns(
).group_by(
    pl.col("MONTH"),
).agg(
    pl.col("TMAX").mean().round(2).alias("TMAX-AVG"),
    pl.col("TMIN").mean().round(2).alias("TMIN-AVG"),
    pl.col("TMAX").max(),
    pl.col("TMIN").min(),
).sort(
    "MONTH",
)

# Display Month Statistics
fig_month = go.Figure()
lines = (("Max Temp", "TMAX", "red"),
         ("Avg Max Temp", "TMAX-AVG", "magenta"),
         ("Avg Min Temp", "TMIN-AVG", "cyan"),
         ("Min Temp", "TMIN", "blue"))

for name, col, color in lines:
    fig_month.add_trace(
        go.Scatter(
            x=df_month['MONTH'].to_list(), 
            y=df_month[col].to_list(), 
            mode="lines+markers", 
            name=name, 
            line=dict(color=color, width=2)))
fig_month.update_layout(
    title = 'Temperature by Month',
    xaxis_title = 'Month',
    yaxis_title = 'Temperature',
    xaxis=dict(tickmode="linear", tick0=1, dtick=1, range=[1, 12])
)
fig_month.show()

# Display Year Statistics
fig_year = go.Figure()
lines = (("Max Temp", "TMAX", "red"),
         ("Avg Max Temp", "TMAX-AVG", "magenta"),
         ("Avg Min Temp", "TMIN-AVG", "cyan"),
         ("Min Temp", "TMIN", "blue"))

for name, col, color in lines:
    fig_year.add_trace(
        go.Scatter(
            x=df_year['YEAR'].to_list(), 
            y=df_year[col].to_list(), 
            mode="lines+markers", 
            name=name, 
            line=dict(color=color, width=2)))
fig_year.update_layout(
    title = 'Temperature by Year',
    xaxis_title = 'Year',
    yaxis_title = 'Temperature',
)
fig_year.show()


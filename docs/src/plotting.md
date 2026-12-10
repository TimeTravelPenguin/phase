# Plotting

There are many useful and powerful tools designed for producing visualisations of
complex-valued functions. Traditionally, you would create your visualisation in a 3rd
party tool, such as in Python.

This approach is oftentimes preferable, but with the growth and development of Typst, we
can make things significantly more convenient.

## Why are complex-valued visualisations so hard?

To answer that question, let us start with some basics.

A function $f$ that maps a _real number_ to another real number is denoted $f : RR -> RR$.
Computers are very capable of working with these kinds of functions. In fact, you are most
likely able to easily intuit any basic function, such as $f(x) = x^2$.

Similarly, a we can talk about functions that maps a value to a point in 2D space, or vice
versa, using $f : RR -> RR^2$ or $f : RR^2 -> RR$. In the former case, we can
visualise a value being mapped somewhere on the $x-y$ plane; something like how time might
be mapped to distance and cost, if describing the travel costs of a road trip. In the
latter case, we might imagine how a point on the $x-y$ plane is mapped to a value; which
is the case when computing the area of a rectangle.

```typst,render
#let x = lq.linspace(0, 10)
#let y = x.map(x => calc.sin(0.1 * x * x))

#figure(
    lq.diagram(
      width: 10cm,
      xlabel: [Time $t$],
      ylabel: [Cost $C(t)$],
      lq.plot(x, y),
      lq.plot(x, x => calc.sin(x + 0.541))
    )
)
```

What both cases have in common is that they are both simple to conceptualise and plot.
Both of the previous two examples can be expressed as a 3D plot (however, it might not
always look pretty). In short, most common visualisation scenarios are relatively simple.

Complex functions are different. A complex function $f : CC -> CC$ (oftentimes equivalent
to some function $g : RR^2 -> RR^2$) has a 2D input _and_ output. We therefore need
**four** dimensions to visualise.

Similar to our possibly clunky solution before, where we embed our data into 3D, there are
ways to explore complex functions. These approaches come with technical challenges that
you would not normally come across or need to consider.

use ruststep::{ast::DataSection, tables::*};
use std::str::FromStr;
use truck_geometry::prelude::*;
use truck_stepio::r#in::*;

/// A half circle of radius 1 from (-1, 0, 0) to (1, 0, 0) through (0, -1, 0), given both as a
/// circle and as a line in the parameter space of a cylinder, u from π to 2π. Its end lies on the
/// seam of the cylinder, where u = 0 and u = 2π give the same point.
const SEAM_HALF_CIRCLE: &str = "DATA;
#1 = EDGE_CURVE('',#2,#4,#6,.T.);
#2 = VERTEX_POINT('',#3);
#3 = CARTESIAN_POINT('',(-1.,0.,0.));
#4 = VERTEX_POINT('',#5);
#5 = CARTESIAN_POINT('',(1.,0.,0.));
#6 = SURFACE_CURVE('',#7,(#12),.PCURVE_S1.);
#7 = CIRCLE('',#8,1.);
#8 = AXIS2_PLACEMENT_3D('',#9,#10,#11);
#9 = CARTESIAN_POINT('',(0.,0.,0.));
#10 = DIRECTION('',(0.,0.,1.));
#11 = DIRECTION('',(1.,0.,0.));
#12 = PCURVE('',#13,#14);
#13 = CYLINDRICAL_SURFACE('',#8,1.);
#14 = DEFINITIONAL_REPRESENTATION('',(#15),#19);
#15 = LINE('',#16,#17);
#16 = CARTESIAN_POINT('',(0.,0.));
#17 = VECTOR('',#18,1.);
#18 = DIRECTION('',(1.,0.));
#19 = ( GEOMETRIC_REPRESENTATION_CONTEXT(2) PARAMETRIC_REPRESENTATION_CONTEXT() REPRESENTATION_CONTEXT('2D SPACE','') );
ENDSEC;
";

#[test]
fn surface_curve_ending_on_seam() {
    let data_section = DataSection::from_str(SEAM_HALF_CIRCLE).unwrap();
    let table = Table::from_data_section(&data_section);
    let edge: EdgeCurve = EntityTable::<EdgeCurveHolder>::get_owned(&table, 1).unwrap();
    let curve = edge.parse_curve3d().unwrap();
    let (t0, t1) = curve.range_tuple();
    assert_near!(curve.subs(t0), Point3::new(-1.0, 0.0, 0.0));
    assert_near!(curve.subs((t0 + t1) / 2.0), Point3::new(0.0, -1.0, 0.0));
    assert_near!(curve.subs(t1), Point3::new(1.0, 0.0, 0.0));
}

/// An edge from (1, 0, 0) to (3, 0, 0) on a line drawn as a B-spline from (0, 0, 0) to
/// (10, 0, 0), with a pcurve as master representation, as Open CASCADE writes chamfer edges.
fn partial_bspline_edge(same_sense: bool) -> String {
    let (start, end) = if same_sense {
        ("#2", "#4")
    } else {
        ("#4", "#2")
    };
    let sense = if same_sense { ".T." } else { ".F." };
    format!(
        "DATA;
#1 = EDGE_CURVE('',{start},{end},#6,{sense});
#2 = VERTEX_POINT('',#3);
#3 = CARTESIAN_POINT('',(1.,0.,0.));
#4 = VERTEX_POINT('',#5);
#5 = CARTESIAN_POINT('',(3.,0.,0.));
#6 = SURFACE_CURVE('',#7,(#10),.PCURVE_S1.);
#7 = B_SPLINE_CURVE_WITH_KNOTS('',1,(#8,#9),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.PIECEWISE_BEZIER_KNOTS.);
#8 = CARTESIAN_POINT('',(0.,0.,0.));
#9 = CARTESIAN_POINT('',(10.,0.,0.));
#10 = PCURVE('',#11,#16);
#11 = PLANE('',#12);
#12 = AXIS2_PLACEMENT_3D('',#13,#14,#15);
#13 = CARTESIAN_POINT('',(0.,0.,0.));
#14 = DIRECTION('',(0.,0.,1.));
#15 = DIRECTION('',(1.,0.,0.));
#16 = DEFINITIONAL_REPRESENTATION('',(#17),#21);
#17 = LINE('',#18,#19);
#18 = CARTESIAN_POINT('',(0.,0.));
#19 = VECTOR('',#20,1.);
#20 = DIRECTION('',(1.,0.));
#21 = ( GEOMETRIC_REPRESENTATION_CONTEXT(2) PARAMETRIC_REPRESENTATION_CONTEXT() REPRESENTATION_CONTEXT('2D SPACE','') );
ENDSEC;
"
    )
}

fn parse_edge(step: &str) -> step_geometry::Curve3D {
    let data_section = DataSection::from_str(step).unwrap();
    let table = Table::from_data_section(&data_section);
    let edge: EdgeCurve = EntityTable::<EdgeCurveHolder>::get_owned(&table, 1).unwrap();
    edge.parse_curve3d().unwrap()
}

#[test]
fn bspline_edge_curve_is_trimmed_to_its_vertices() {
    let curve = parse_edge(&partial_bspline_edge(true));
    let (t0, t1) = curve.range_tuple();
    assert_near!(curve.subs(t0), Point3::new(1.0, 0.0, 0.0));
    assert_near!(curve.subs((t0 + t1) / 2.0), Point3::new(2.0, 0.0, 0.0));
    assert_near!(curve.subs(t1), Point3::new(3.0, 0.0, 0.0));
}

#[test]
fn reversed_bspline_edge_curve_is_trimmed_to_its_vertices() {
    let curve = parse_edge(&partial_bspline_edge(false));
    let (t0, t1) = curve.range_tuple();
    assert_near!(curve.subs(t0), Point3::new(3.0, 0.0, 0.0));
    assert_near!(curve.subs(t1), Point3::new(1.0, 0.0, 0.0));
}

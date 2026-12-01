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

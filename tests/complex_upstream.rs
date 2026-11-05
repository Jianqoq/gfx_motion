// Generated from unmodified Motion 3a1eeca4692d5a01db86f70f6647af60816ec846. Do not edit samples.
use gfx_motion::complex::{Complex, ComplexMixer};
#[test]
fn pinned_upstream_complex_values() {
    {
        let mixer = ComplexMixer::new("0px", "100px").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "-20px");
        assert_eq!(mixer.sample(0.0).unwrap(), "0px");
        assert_eq!(mixer.sample(0.25).unwrap(), "25px");
        assert_eq!(mixer.sample(0.5).unwrap(), "50px");
        assert_eq!(mixer.sample(1.0).unwrap(), "100px");
        assert_eq!(mixer.sample(1.2).unwrap(), "120px");
    }
    {
        let mixer = ComplexMixer::new("-10%", "30%").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "-18%");
        assert_eq!(mixer.sample(0.0).unwrap(), "-10%");
        assert_eq!(mixer.sample(0.25).unwrap(), "0%");
        assert_eq!(mixer.sample(0.5).unwrap(), "10%");
        assert_eq!(mixer.sample(1.0).unwrap(), "30%");
        assert_eq!(mixer.sample(1.2).unwrap(), "38%");
    }
    {
        let mixer =
            ComplexMixer::new("translateX(0px) scale(1)", "translateX(100px) scale(2)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "translateX(-20px) scale(0.8)");
        assert_eq!(mixer.sample(0.0).unwrap(), "translateX(0px) scale(1)");
        assert_eq!(mixer.sample(0.25).unwrap(), "translateX(25px) scale(1.25)");
        assert_eq!(mixer.sample(0.5).unwrap(), "translateX(50px) scale(1.5)");
        assert_eq!(mixer.sample(1.0).unwrap(), "translateX(100px) scale(2)");
        assert_eq!(mixer.sample(1.2).unwrap(), "translateX(120px) scale(2.2)");
    }
    {
        let mixer = ComplexMixer::new(
            "matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)",
            "matrix3d(2,0,0,0,0,2,0,0,0,0,2,0,10,20,0,1)",
        )
        .unwrap();
        assert_eq!(
            mixer.sample(-0.2).unwrap(),
            "matrix3d(0.8,0,0,0,0,0.8,0,0,0,0,0.8,0,-2,-4,0,1)"
        );
        assert_eq!(
            mixer.sample(0.0).unwrap(),
            "matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)"
        );
        assert_eq!(
            mixer.sample(0.25).unwrap(),
            "matrix3d(1.25,0,0,0,0,1.25,0,0,0,0,1.25,0,2.5,5,0,1)"
        );
        assert_eq!(
            mixer.sample(0.5).unwrap(),
            "matrix3d(1.5,0,0,0,0,1.5,0,0,0,0,1.5,0,5,10,0,1)"
        );
        assert_eq!(
            mixer.sample(1.0).unwrap(),
            "matrix3d(2,0,0,0,0,2,0,0,0,0,2,0,10,20,0,1)"
        );
        assert_eq!(
            mixer.sample(1.2).unwrap(),
            "matrix3d(2.2,0,0,0,0,2.2,0,0,0,0,2.2,0,12,24,0,1)"
        );
    }
    {
        let mixer = ComplexMixer::new("#fff", "#000").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "rgba(255, 255, 255, 1)");
        assert_eq!(mixer.sample(0.0).unwrap(), "rgba(255, 255, 255, 1)");
        assert_eq!(mixer.sample(0.25).unwrap(), "rgba(221, 221, 221, 1)");
        assert_eq!(mixer.sample(0.5).unwrap(), "rgba(180, 180, 180, 1)");
        assert_eq!(mixer.sample(1.0).unwrap(), "rgba(0, 0, 0, 1)");
        assert_eq!(mixer.sample(1.2).unwrap(), "rgba(0, 0, 0, 1)");
    }
    {
        let mixer = ComplexMixer::new("#f008", "#00ff").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "rgba(255, 0, 0, 0.44)");
        assert_eq!(mixer.sample(0.0).unwrap(), "rgba(255, 0, 0, 0.53333)");
        assert_eq!(mixer.sample(0.25).unwrap(), "rgba(221, 0, 128, 0.65)");
        assert_eq!(mixer.sample(0.5).unwrap(), "rgba(180, 0, 180, 0.76667)");
        assert_eq!(mixer.sample(1.0).unwrap(), "rgba(0, 0, 255, 1)");
        assert_eq!(mixer.sample(1.2).unwrap(), "rgba(0, 0, 255, 1)");
    }
    {
        let mixer = ComplexMixer::new("#ff000080", "rgba(0, 0, 255, 1)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "rgba(255, 0, 0, 0.40235)");
        assert_eq!(mixer.sample(0.0).unwrap(), "rgba(255, 0, 0, 0.50196)");
        assert_eq!(mixer.sample(0.25).unwrap(), "rgba(221, 0, 128, 0.62647)");
        assert_eq!(mixer.sample(0.5).unwrap(), "rgba(180, 0, 180, 0.75098)");
        assert_eq!(mixer.sample(1.0).unwrap(), "rgba(0, 0, 255, 1)");
        assert_eq!(mixer.sample(1.2).unwrap(), "rgba(0, 0, 255, 1)");
    }
    {
        let mixer = ComplexMixer::new("hsl(0, 100%, 50%)", "hsla(120, 100%, 50%, 0.5)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "rgba(255, 0, 0, 1)");
        assert_eq!(mixer.sample(0.0).unwrap(), "rgba(255, 0, 0, 1)");
        assert_eq!(mixer.sample(0.25).unwrap(), "rgba(221, 128, 0, 0.875)");
        assert_eq!(mixer.sample(0.5).unwrap(), "rgba(180, 180, 0, 0.75)");
        assert_eq!(mixer.sample(1.0).unwrap(), "rgba(0, 255, 0, 0.5)");
        assert_eq!(mixer.sample(1.2).unwrap(), "rgba(0, 255, 0, 0.4)");
    }
    {
        let mixer = ComplexMixer::new("rgb(100%, 0%, 50%)", "rgb(0 100 150 / .5)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "rgba(110, 0, 0, 1)");
        assert_eq!(mixer.sample(0.0).unwrap(), "rgba(100, 0, 50, 1)");
        assert_eq!(mixer.sample(0.25).unwrap(), "rgba(87, 50, 87, 0.875)");
        assert_eq!(mixer.sample(0.5).unwrap(), "rgba(71, 71, 112, 0.75)");
        assert_eq!(mixer.sample(1.0).unwrap(), "rgba(0, 100, 150, 0.5)");
        assert_eq!(mixer.sample(1.2).unwrap(), "rgba(0, 110, 163, 0.4)");
    }
    {
        let mixer = ComplexMixer::new("0px 0px 10px #fff", "10px 20px 30px #000").unwrap();
        assert_eq!(
            mixer.sample(-0.2).unwrap(),
            "-2px -4px 6px rgba(255, 255, 255, 1)"
        );
        assert_eq!(
            mixer.sample(0.0).unwrap(),
            "0px 0px 10px rgba(255, 255, 255, 1)"
        );
        assert_eq!(
            mixer.sample(0.25).unwrap(),
            "2.5px 5px 15px rgba(221, 221, 221, 1)"
        );
        assert_eq!(
            mixer.sample(0.5).unwrap(),
            "5px 10px 20px rgba(180, 180, 180, 1)"
        );
        assert_eq!(
            mixer.sample(1.0).unwrap(),
            "10px 20px 30px rgba(0, 0, 0, 1)"
        );
        assert_eq!(
            mixer.sample(1.2).unwrap(),
            "12px 24px 34px rgba(0, 0, 0, 1)"
        );
    }
    {
        let mixer =
            ComplexMixer::new("rgba(255,0,0,1) 0px 10px", "20px 30px rgba(0,0,255,0.5)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "-4px 6px rgba(255, 0, 0, 1)");
        assert_eq!(mixer.sample(0.0).unwrap(), "0px 10px rgba(255, 0, 0, 1)");
        assert_eq!(
            mixer.sample(0.25).unwrap(),
            "5px 15px rgba(221, 0, 128, 0.875)"
        );
        assert_eq!(
            mixer.sample(0.5).unwrap(),
            "10px 20px rgba(180, 0, 180, 0.75)"
        );
        assert_eq!(mixer.sample(1.0).unwrap(), "20px 30px rgba(0, 0, 255, 0.5)");
        assert_eq!(mixer.sample(1.2).unwrap(), "24px 34px rgba(0, 0, 255, 0.4)");
    }
    {
        let mixer = ComplexMixer::new("translate(1px, 2px, 3px)", "translate(10px, 20px)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "translate(-0.8px, -1.6px)");
        assert_eq!(mixer.sample(0.0).unwrap(), "translate(1px, 2px)");
        assert_eq!(mixer.sample(0.25).unwrap(), "translate(3.25px, 6.5px)");
        assert_eq!(mixer.sample(0.5).unwrap(), "translate(5.5px, 11px)");
        assert_eq!(mixer.sample(1.0).unwrap(), "translate(10px, 20px)");
        assert_eq!(mixer.sample(1.2).unwrap(), "translate(11.8px, 23.6px)");
    }
    {
        let mixer = ComplexMixer::new("translate(1px)", "translate(10px,20px)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "translate(1px)");
        assert_eq!(mixer.sample(0.0).unwrap(), "translate(1px)");
        assert_eq!(mixer.sample(0.25).unwrap(), "translate(10px,20px)");
        assert_eq!(mixer.sample(0.5).unwrap(), "translate(10px,20px)");
        assert_eq!(mixer.sample(1.0).unwrap(), "translate(10px,20px)");
        assert_eq!(mixer.sample(1.2).unwrap(), "translate(10px,20px)");
    }
    {
        let mixer =
            ComplexMixer::new("M0 0 L10 20 C1 2 3 4 5 6", "M10 20 L30 40 C2 3 4 5 6 7").unwrap();
        assert_eq!(
            mixer.sample(-0.2).unwrap(),
            "M-2 -4 L6 16 C0.8 1.8 2.8 3.8 4.8 5.8"
        );
        assert_eq!(mixer.sample(0.0).unwrap(), "M0 0 L10 20 C1 2 3 4 5 6");
        assert_eq!(
            mixer.sample(0.25).unwrap(),
            "M2.5 5 L15 25 C1.25 2.25 3.25 4.25 5.25 6.25"
        );
        assert_eq!(
            mixer.sample(0.5).unwrap(),
            "M5 10 L20 30 C1.5 2.5 3.5 4.5 5.5 6.5"
        );
        assert_eq!(mixer.sample(1.0).unwrap(), "M10 20 L30 40 C2 3 4 5 6 7");
        assert_eq!(
            mixer.sample(1.2).unwrap(),
            "M12 24 L34 44 C2.2 3.2 4.2 5.2 6.2 7.2"
        );
    }
    {
        let mixer =
            ComplexMixer::new("calc(var(--gap, 10px) / 5)", "calc(var(--gap, 20px) / 10)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "calc(var(--gap, 10px) / 4)");
        assert_eq!(mixer.sample(0.0).unwrap(), "calc(var(--gap, 10px) / 5)");
        assert_eq!(mixer.sample(0.25).unwrap(), "calc(var(--gap, 20px) / 6.25)");
        assert_eq!(mixer.sample(0.5).unwrap(), "calc(var(--gap, 20px) / 7.5)");
        assert_eq!(mixer.sample(1.0).unwrap(), "calc(var(--gap, 20px) / 10)");
        assert_eq!(mixer.sample(1.2).unwrap(), "calc(var(--gap, 20px) / 11)");
    }
    {
        let mixer = ComplexMixer::new("var(--a, calc(10px + var(--b, 2px)))", "var(--c)").unwrap();
        assert_eq!(
            mixer.sample(-0.2).unwrap(),
            "var(--a, calc(10px + var(--b, 2px)))"
        );
        assert_eq!(
            mixer.sample(0.0).unwrap(),
            "var(--a, calc(10px + var(--b, 2px)))"
        );
        assert_eq!(mixer.sample(0.25).unwrap(), "var(--c)");
        assert_eq!(mixer.sample(0.5).unwrap(), "var(--c)");
        assert_eq!(mixer.sample(1.0).unwrap(), "var(--c)");
        assert_eq!(mixer.sample(1.2).unwrap(), "var(--c)");
    }
    {
        let mixer = ComplexMixer::new("none", "block").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "none");
        assert_eq!(mixer.sample(0.0).unwrap(), "none");
        assert_eq!(mixer.sample(0.25).unwrap(), "block");
        assert_eq!(mixer.sample(0.5).unwrap(), "block");
        assert_eq!(mixer.sample(1.0).unwrap(), "block");
        assert_eq!(mixer.sample(1.2).unwrap(), "block");
    }
    {
        let mixer = ComplexMixer::new("block", "none").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "block");
        assert_eq!(mixer.sample(0.0).unwrap(), "block");
        assert_eq!(mixer.sample(0.25).unwrap(), "block");
        assert_eq!(mixer.sample(0.5).unwrap(), "block");
        assert_eq!(mixer.sample(1.0).unwrap(), "none");
        assert_eq!(mixer.sample(1.2).unwrap(), "none");
    }
    {
        let mixer = ComplexMixer::new("hidden", "visible").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "hidden");
        assert_eq!(mixer.sample(0.0).unwrap(), "hidden");
        assert_eq!(mixer.sample(0.25).unwrap(), "visible");
        assert_eq!(mixer.sample(0.5).unwrap(), "visible");
        assert_eq!(mixer.sample(1.0).unwrap(), "visible");
        assert_eq!(mixer.sample(1.2).unwrap(), "visible");
    }
    {
        let mixer = ComplexMixer::new("visible", "hidden").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "visible");
        assert_eq!(mixer.sample(0.0).unwrap(), "visible");
        assert_eq!(mixer.sample(0.25).unwrap(), "visible");
        assert_eq!(mixer.sample(0.5).unwrap(), "visible");
        assert_eq!(mixer.sample(1.0).unwrap(), "hidden");
        assert_eq!(mixer.sample(1.2).unwrap(), "hidden");
    }
    {
        let mixer = ComplexMixer::new("none", "hidden").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "none");
        assert_eq!(mixer.sample(0.0).unwrap(), "none");
        assert_eq!(mixer.sample(0.25).unwrap(), "hidden");
        assert_eq!(mixer.sample(0.5).unwrap(), "hidden");
        assert_eq!(mixer.sample(1.0).unwrap(), "hidden");
        assert_eq!(mixer.sample(1.2).unwrap(), "hidden");
    }
    {
        let mixer = ComplexMixer::new("block", "inline").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "inline");
        assert_eq!(mixer.sample(0.0).unwrap(), "inline");
        assert_eq!(mixer.sample(0.25).unwrap(), "inline");
        assert_eq!(mixer.sample(0.5).unwrap(), "inline");
        assert_eq!(mixer.sample(1.0).unwrap(), "inline");
        assert_eq!(mixer.sample(1.2).unwrap(), "inline");
    }
    {
        let mixer = ComplexMixer::new("红色 0px", "蓝色 20px").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "蓝色 -4px");
        assert_eq!(mixer.sample(0.0).unwrap(), "蓝色 0px");
        assert_eq!(mixer.sample(0.25).unwrap(), "蓝色 5px");
        assert_eq!(mixer.sample(0.5).unwrap(), "蓝色 10px");
        assert_eq!(mixer.sample(1.0).unwrap(), "蓝色 20px");
        assert_eq!(mixer.sample(1.2).unwrap(), "蓝色 24px");
    }
    {
        let mixer = ComplexMixer::new("-.5px", ".5px").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "-0.7px");
        assert_eq!(mixer.sample(0.0).unwrap(), "-0.5px");
        assert_eq!(mixer.sample(0.25).unwrap(), "-0.25px");
        assert_eq!(mixer.sample(0.5).unwrap(), "0px");
        assert_eq!(mixer.sample(1.0).unwrap(), "0.5px");
        assert_eq!(mixer.sample(1.2).unwrap(), "0.7px");
    }
    {
        let mixer =
            ComplexMixer::new("blur(0px) brightness(1)", "blur(20px) brightness(2)").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "blur(-4px) brightness(0.8)");
        assert_eq!(mixer.sample(0.0).unwrap(), "blur(0px) brightness(1)");
        assert_eq!(mixer.sample(0.25).unwrap(), "blur(5px) brightness(1.25)");
        assert_eq!(mixer.sample(0.5).unwrap(), "blur(10px) brightness(1.5)");
        assert_eq!(mixer.sample(1.0).unwrap(), "blur(20px) brightness(2)");
        assert_eq!(mixer.sample(1.2).unwrap(), "blur(24px) brightness(2.2)");
    }
    {
        let mixer = ComplexMixer::new("red", "blue").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "blue");
        assert_eq!(mixer.sample(0.0).unwrap(), "blue");
        assert_eq!(mixer.sample(0.25).unwrap(), "blue");
        assert_eq!(mixer.sample(0.5).unwrap(), "blue");
        assert_eq!(mixer.sample(1.0).unwrap(), "blue");
        assert_eq!(mixer.sample(1.2).unwrap(), "blue");
    }
    {
        let mixer = ComplexMixer::new("#fff 0px", "0px").unwrap();
        assert_eq!(mixer.sample(-0.2).unwrap(), "#fff 0px");
        assert_eq!(mixer.sample(0.0).unwrap(), "#fff 0px");
        assert_eq!(mixer.sample(0.25).unwrap(), "0px");
        assert_eq!(mixer.sample(0.5).unwrap(), "0px");
        assert_eq!(mixer.sample(1.0).unwrap(), "0px");
        assert_eq!(mixer.sample(1.2).unwrap(), "0px");
    }
}
#[test]
fn pinned_upstream_animatable_none() {
    assert_eq!(
        Complex::parse("10px 20px 5px #f00")
            .unwrap()
            .animatable_none(),
        "0px 0px 0px rgba(255, 0, 0, 0)"
    );
    assert_eq!(
        Complex::parse("calc(var(--gap) / 5)")
            .unwrap()
            .animatable_none(),
        "calc(var(--gap) / 5)"
    );
    assert_eq!(
        Complex::parse("calc(20px / 2 + 5px)")
            .unwrap()
            .animatable_none(),
        "calc(0px / 2 + 0px)"
    );
    assert_eq!(
        Complex::parse("translateX(10px) scale(2)")
            .unwrap()
            .animatable_none(),
        "translateX(0px) scale(0)"
    );
    assert_eq!(
        Complex::parse("matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)")
            .unwrap()
            .animatable_none(),
        "matrix3d(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0)"
    );
    assert_eq!(
        Complex::parse("rgba(30, 60, 90, .5)")
            .unwrap()
            .animatable_none(),
        "rgba(30, 60, 90, 0)"
    );
    assert_eq!(
        Complex::parse("var(--opaque, 100px)")
            .unwrap()
            .animatable_none(),
        "var(--opaque, 100px)"
    );
    assert_eq!(
        Complex::parse("M10 20 L30 40").unwrap().animatable_none(),
        "M0 0 L0 0"
    );
}

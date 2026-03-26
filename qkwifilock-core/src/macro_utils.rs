macro_rules! multiline_attr {
    { #!$attr:tt $($its:item)+ } => {
        $(
            #$attr
            $its
        )+
    };
}

pub(crate) use multiline_attr;

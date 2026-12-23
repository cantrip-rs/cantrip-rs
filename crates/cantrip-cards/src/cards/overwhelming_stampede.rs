use cantrip_api::*;
use cantrip_mechanics::greatest_power;
use cantrip_oracle as oracle;

pub static CARD: CardDef =
    CardDef { spell: spell(&[], greatest_power::creatures_you_control_gain_trample_and_get_plus_the_greatest_power), ..oracle::OVERWHELMING_STAMPEDE };

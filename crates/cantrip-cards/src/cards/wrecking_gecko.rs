use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        ability(cost("{6}{G}{G}"), effects::this_gets_and_gains_trample::<4, 4>, "{6}{G}{G}: This creature gets +4/+4 and gains trample until end of turn."),
    ],
    ..oracle::WRECKING_GECKO
};

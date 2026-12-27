use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{self, SQUAD}};
use cantrip_oracle as oracle;

/// "Squad {2}" (CR 702.157a), and "When this creature enters, each player sacrifices a creature of their choice." (CR 701.21a),
/// as Fleshbag Marauder does it.
pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{2}")),
    abilities: &[
        SQUAD,
        triggered(
            triggers::THIS_ENTERS,
            effects::each_player_sacrifices_creatures::<1>,
            "When this creature enters, each player sacrifices a creature of their choice.",
        ),
    ],
    ..oracle::WASTELAND_RAIDER
};

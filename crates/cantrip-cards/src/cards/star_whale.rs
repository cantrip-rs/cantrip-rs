use cantrip_api::*;
use cantrip_mechanics::{statics, suspend, triggers::ward};
use cantrip_oracle as oracle;

/// "Other creatures you control have ward {2}." Each creature gets a ward ability of its own (CR 113.2c,
/// `statics::grant_delayed_ability`), as Hexing Squelcher and Flowering of the White Tree grant theirs.
pub static CARD: CardDef = CardDef {
    delayed: &[ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::grant_delayed_ability,
        "Other creatures you control have ward {2}.",
    )],
    abilities: &[suspend::ability(mana("{1}{U}"), "Suspend 6\u{2014}{1}{U}")],
    suspend: Some(SuspendDef { count: 6, cost: mana("{1}{U}") }),
    ..oracle::STAR_WHALE
};

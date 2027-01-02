use cantrip_api::*;
use cantrip_mechanics::{attach, licid, targets};
use cantrip_oracle as oracle;

/// The Aura takes the creature in layer 2, before layer 4 makes the Licid an Aura (CR 613.1b, 613.1d): what it enchants is a fact of the
/// attachment, not of its types. "You" is the Licid's controller, whoever that comes to be, while the payment stays with the player
/// whose activation made the effect (CR 116.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        licid::become_an_aura(
            cost("{1}{U}{U}"),
            "{1}{U}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.",
        ),
    ],
    statics: &[control_changing(attach::attached_object, "You control enchanted creature.")],
    delayed: &[licid::pay_to_end(cost("{U}"), "You may pay {U} to end this effect.")],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::DOMINATING_LICID
};

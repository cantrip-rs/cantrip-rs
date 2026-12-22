use cantrip_api::*;
use cantrip_mechanics::{effects, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Archpriest of Iona's power is equal to the number of creatures in your party" (CR 604.3, 700.8a, layer 7a): a
/// characteristic-defining ability, counted among the creatures its controller controls as the earlier layers left them, the
/// Archpriest itself among them if it is a Cleric, Rogue, Warrior or Wizard.
fn power_is_creatures_in_your_party(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = q.controller(source);
    chars.power = Some(party::size_in_layers(q, controller) as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_creatures_in_your_party,
        "Archpriest of Iona's power is equal to the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)",
    )],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_and_gains_flying::<1, 1>,
        "At the beginning of combat on your turn, if you have a full party, target creature gets +1/+1 and gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])
    .condition(party::you_have_a_full_party)],
    ..oracle::ARCHPRIEST_OF_IONA
};

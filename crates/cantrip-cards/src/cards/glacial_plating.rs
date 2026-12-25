use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cumulative_upkeep, cumulative_upkeep::Payment, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{S}")),
            "Cumulative upkeep {S} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it. {S} can be paid with one mana from a snow source.)"
        )],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_pt_per_counter_on_this::<{ CounterKind::Age as usize }, 3, 3>,
        "Enchanted creature gets +3/+3 for each age counter on this Aura.",
    )],
    ..oracle::GLACIAL_PLATING
};

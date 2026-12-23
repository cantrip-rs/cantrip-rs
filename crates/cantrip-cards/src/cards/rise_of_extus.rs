use cantrip_api::*;
use cantrip_mechanics::{learn, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. Exile up to one target instant or sorcery card from a graveyard. Learn." (CR 608.2b-c, 701.48a): each
/// target still legal is exiled, and learning happens whatever was exiled.
fn exile_both_then_learn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for slot in 0..2 {
        if let Some(target) = targets::object(g, item, slot) {
            g.exile_all(&[target]);
        }
    }
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, up_to_one(targets::instant_or_sorcery_in_a_graveyard_filter)], exile_both_then_learn),
    ..oracle::RISE_OF_EXTUS
};

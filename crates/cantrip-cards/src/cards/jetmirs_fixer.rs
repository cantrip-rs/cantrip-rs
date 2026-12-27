use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 until end of turn. If mana from a Treasure was spent to activate this ability, put a +1/+1 counter on
/// this creature instead" (CR 601.2h by way of 602.2b, 608.2c): one or the other.
fn pump_or_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if spent::mana_from_a_treasure_spent_to_activate(g, item) {
        effects::plus_one_counter_on_this(g, item)
    } else {
        effects::this_gets::<1, 1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}{G}"),
        pump_or_counter,
        "{R}{G}: This creature gets +1/+1 until end of turn. If mana from a Treasure was spent to activate this ability, put a +1/+1 counter on this creature instead.",
    )],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::JETMIRS_FIXER
};

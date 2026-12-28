use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

fn damage_three_or_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_attacked_with(g, item.controller) > 0 {
        effects::damage_first_target::<6>(g, item)
    } else {
        effects::damage_first_target::<3>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_three_or_six),
    ..oracle::FIRECANNON_BLAST
};

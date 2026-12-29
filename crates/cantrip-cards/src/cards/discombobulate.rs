use cantrip_api::*;
use cantrip_mechanics::{effects, library::look_at_top_put_back_in_any_order, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Look at the top four cards of your library, then put them back in any order." (CR 701.6a, 401.4): the four
/// are looked at also when the spell can't be countered, and nothing is shuffled. With its one target gone the spell doesn't
/// resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 4)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::DISCOMBOBULATE };

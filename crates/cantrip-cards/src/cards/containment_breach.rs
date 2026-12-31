use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. If its mana value is 2 or less, create a 1/1 black and green Pest creature token with
/// 'When this token dies, you gain 1 life.'" The mana value is the permanent's own, as it last was on the battlefield if it was
/// destroyed (CR 608.2h); one that was not destroyed counts too.
fn destroy_and_make_pest_if_small(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let small = g.mana_value(target) <= 2;
    effects::destroy_first_target(g, item)?;
    if small {
        g.end_sentence();
        tokens::create(g, item.controller, &tokens::PEST, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_and_make_pest_if_small), ..oracle::CONTAINMENT_BREACH };

/// The 1/1 black and green Pest creature token the spell makes.
pub static EXTRA: &[&CardDef] = &[&tokens::PEST];

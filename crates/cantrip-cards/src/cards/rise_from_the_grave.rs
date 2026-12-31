use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "That creature is a black Zombie in addition to its other colors and types" (CR 105.3, 205.1b): what it enters as (CR 614.12).
static AS_A_BLACK_ZOMBIE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], adds_colors: ColorSet::of(Color::Black), ..EntersAs::NONE };

/// "Put target creature card from a graveyard onto the battlefield under your control. That creature is a black Zombie in
/// addition to its other colors and types." (CR 110.2a): under the caster's control, with the added color and type.
fn put_a_black_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_as(card, item.controller, item, &AS_A_BLACK_ZOMBIE_TOO)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], put_a_black_zombie), ..oracle::RISE_FROM_THE_GRAVE };

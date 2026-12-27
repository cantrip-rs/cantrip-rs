use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target permanent, except it's a 4/4 Dragon creature with flying in addition to its other
/// types." (CR 707.2, 707.9b, 111.1): the exceptions are copiable values, so a copy of the token has them too. Nothing happens
/// if the target is no longer legal (CR 608.2b).
fn dragon_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let values = g
        .copiable_values(permanent)
        .sized(4, 4)
        .with_type(CardType::Creature)
        .with_subtype(dragon)
        .with_keyword(Keyword::Flying);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "Target player draws cards equal to the greatest mana value among permanents you control." (CR 202.3, 608.2h): read as this
/// mode is followed, so the first mode's token counts.
fn draw_for_the_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id)).max().unwrap_or(0);
    effects::target_player_draws(g, item, 0, greatest);
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): any
/// player's commander counts (CR 903.3d); both run in printed order (CR 608.2c), each with its own target.
static MODAL: ModalDef = modes(&[
    mode(dragon_copy, "Create a token that's a copy of target permanent, except it's a 4/4 Dragon creature with flying in addition to its other types.")
        .targets(&[targets::PERMANENT]),
    mode(draw_for_the_greatest, "Target player draws cards equal to the greatest mana value among permanents you control.")
        .targets(&[targets::PLAYER]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::WILL_OF_THE_TEMUR };

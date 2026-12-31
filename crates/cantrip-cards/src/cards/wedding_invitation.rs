use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature can't be blocked this turn. If it's a Vampire, it also gains lifelink until end of turn." (CR 611.2a,
/// 205.3m): whether it is a Vampire, a word of this text (CR 612.2), is asked as this resolves.
fn unblockable_and_lifelink_if_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    if g.chars(creature).has_subtype(vampire) {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this artifact enters, draw a card."),
        ability(
            TAP.and(SACRIFICE_THIS),
            unblockable_and_lifelink_if_vampire,
            "{T}, Sacrifice this artifact: Target creature can't be blocked this turn. If it's a Vampire, it also gains lifelink until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::WEDDING_INVITATION
};

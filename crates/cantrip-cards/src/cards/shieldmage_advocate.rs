use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Return target card from an opponent's graveyard to their hand. Prevent all damage that would be dealt to any target this turn
/// by a source of your choice." (CR 608.2b, 609.7a, 615.1): two targets, each judged for itself. The source is not one: it is
/// chosen as the ability resolves, and only its damage to the second target is prevented.
fn return_card_and_prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    if !g.target_legal(item, 1) {
        return Ok(());
    }
    let to = g.state().target(item, 1);
    let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to, shield: Shield::All };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        return_card_and_prevent,
        "{T}: Return target card from an opponent's graveyard to their hand. Prevent all damage that would be dealt to any target this turn by a source of your choice.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD, targets::ANY])],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE
        .text("Prevent all damage that would be dealt to any target this turn by a source of your choice.")],
    ..oracle::SHIELDMAGE_ADVOCATE
};

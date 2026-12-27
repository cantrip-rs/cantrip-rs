use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_instead_apply, this_would_die};
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains 'If this creature would
/// die, exile it instead.'" (CR 613.1f, 614.1a): the card put onto the battlefield has that ability for as long as nothing takes
/// its abilities away, and only its death is replaced (CR 700.4).
fn cant_stay_away(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(returned) {
        let ability = EffectKind::AddAbility(AbilityRef::delayed(g.card_id(&CARD), 0));
        g.add_effect(item.object, returned, ability, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD], cant_stay_away),
    ways: &[flashback::way(cost("{3}{W}{B}"), "Flashback {3}{W}{B}")],
    delayed: &[given_replacement(
        replacement(ReplacementKind::ZoneChange, this_would_die, exile_instead_apply, "exiles it instead of letting it die"),
        "If this creature would die, exile it instead.",
    )],
    ..oracle::CANT_STAY_AWAY
};

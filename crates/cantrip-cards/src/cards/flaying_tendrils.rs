use cantrip_api::*;
use cantrip_mechanics::devoid;
use cantrip_mechanics::effects::all_creatures_get_and_replacement_this_turn;
use cantrip_mechanics::replacements::exile_instead_apply_granted;
use cantrip_oracle as oracle;

/// "If a creature would die this turn" (CR 614.1a, 700.4): a creature of any controller moving from the battlefield to a
/// graveyard, a token included (a token is a creature too, CR 111.1), read for every creature
/// whenever it would die, those that enter later this turn included.
fn would_die(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.chars(z.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], all_creatures_get_and_replacement_this_turn::<-2, -2>),
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, would_die, exile_instead_apply_granted, "exiled instead of dying")
        .text("If a creature would die this turn, exile it instead.")],
    ..oracle::FLAYING_TENDRILS
};

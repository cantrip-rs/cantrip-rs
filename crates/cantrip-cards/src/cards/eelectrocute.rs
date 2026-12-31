use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, replacements, targets};
use cantrip_oracle as oracle;

/// "As long as you've rolled a 6 this turn, you may cast this card from your graveyard" (CR 601.3, 706.2): any die of yours whose result
/// was 6, whatever its number of sides (the ruling).
fn while_you_have_rolled_a_6_this_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player)
        && q.history()
            .select(EventQuery::kind(EventMask::DIE_ROLLED).player(player).this_turn())
            .any(|r| matches!(r.event, Event::DieRolled { result: 6, .. }))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    exile_casts: &[ExileCast { allows: while_you_have_rolled_a_6_this_turn, spell_replacement: Some(0), ..cast_from_your_graveyard::PERMISSION }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::cast_spell_would_go_to_your_graveyard,
        replacements::exile_instead_apply_granted,
        "exiled instead of put into your graveyard",
    )
    .text("If you cast it this way and it would be put into your graveyard, exile it instead.")],
    ..oracle::EELECTROCUTE
};

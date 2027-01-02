use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, lands, library, replacements, statics};
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."
/// (CR 401.4.)
fn look_at_three_take_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

/// "As long as you control a Giant" (CR 601.3): "Giant" is read through this card's words (CR 612.2).
fn while_you_control_a_giant(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player) && statics::you_control_a::<{ lands::sub(Subtype::Giant) }>(q, asker)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_three_take_one),
    // "By paying {U} rather than paying its mana cost" (CR 118.9): the one alternative cost the permission is for.
    exile_casts: &[ExileCast {
        allows: while_you_control_a_giant,
        instead: Some(mana("{U}")),
        spell_replacement: Some(0),
        ..cast_from_your_graveyard::PERMISSION
    }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::cast_spell_would_go_to_your_graveyard,
        replacements::exile_instead_apply_granted,
        "exiled instead of put into your graveyard",
    )
    .text("If you cast this card this way and it would be put into your graveyard, exile it instead.")],
    ..oracle::GLIMPSE_THE_COSMOS
};

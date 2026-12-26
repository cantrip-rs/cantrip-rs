use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, replacements, tokens};
use cantrip_oracle as oracle;

/// "Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells" (CR 106.6). A loyalty ability is no mana ability (CR
/// 605.1a), so it uses the stack.
fn add_three_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_restricted_mana(item.controller, Mana::R, 3, ManaRestriction::INSTANT_OR_SORCERY_SPELLS);
    Ok(())
}

fn make_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- The emblem ---------------------------------------------------------------------------------------------------

pub static EMBLEM: CardDef = CardDef {
    name: "Jaya Ballard emblem",
    has_cost: false,
    granted_ways: &[GrantedWay {
        text: "You may cast instant and sorcery spells from your graveyard.",
        cost: cast_from_your_graveyard::instant_or_sorcery_card,
        permission: true,
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::cast_spell_would_go_to_your_graveyard,
        replacements::exile_instead_apply_granted,
        "exile it instead of putting it into your graveyard",
    )
    .text("If a spell cast this way would be put into your graveyard, exile it instead.")],
    text: "You may cast instant and sorcery spells from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), add_three_red, "+1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells.").produces_mana(),
        ability(loyalty(1), effects::discard_up_to_then_draw_that_many::<3>, "+1: Discard up to three cards, then draw that many cards."),
        ability(
            loyalty(-8),
            make_emblem,
            "\u{2212}8: You get an emblem with \"You may cast instant and sorcery spells from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead.\"",
        ),
    ],
    ..oracle::JAYA_BALLARD
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];

use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets};
use cantrip_oracle as oracle;

/// "Target monocolored instant or sorcery card from your graveyard" (CR 105.2a, 115.1): of exactly one color.
fn monocolored_instant_or_sorcery_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery])
        && matches!(t, Target::Object(id) if q.chars(id).colors.is_monocolored())
}

/// Choose three; you may choose the same mode more than once (CR 700.2d). Each mode has its own targets, run in sequence.
static MODAL: ModalDef = modes(&[
    mode(effects::return_each_target_to_hand, "Return target monocolored instant or sorcery card from your graveyard to your hand.")
        .targets(&[target(monocolored_instant_or_sorcery_in_your_graveyard)]),
    mode(effects::target_creature_gets::<-3, -3>, "Target creature gets -3/-3 until end of turn.").targets(&[targets::CREATURE]),
    mode(
        goad::goad_each_creature_target_player_controls,
        "Goad each creature target player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)",
    )
    .targets(&[targets::PLAYER]),
])
.choose(3, 3)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MAESTROS_CONFLUENCE };

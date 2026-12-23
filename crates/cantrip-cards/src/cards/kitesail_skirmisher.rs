use cantrip_api::*;
use cantrip_mechanics::{combat, effects, encore, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target creature attacking the same player or planeswalker" (CR 115.1, 508.1b): whoever controls it, an attacking creature
/// other than this one whose attack is on what this one attacks, chosen and again as the ability resolves. This creature, if it
/// has left the battlefield, is judged as it last was there (CR 608.2h); removed from combat, it attacks nothing to share.
fn another_attacking_the_same(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(creature) = t else { return false };
    creature != asker.source
        && targets::attacking_creature_filter(q, asker, t)
        && combat::player_or_planeswalker_attacked(q, asker.source).is_some_and(|attacked| combat::attacked_by(q, creature) == attacked)
}

pub static CARD: CardDef = CardDef {
    labels: &["Flying"],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::first_target_gains_flying,
            "Whenever this creature attacks, another target creature attacking the same player or planeswalker gains flying until end of turn.",
        )
        .targets(&[target(another_attacking_the_same)]),
        encore::ability(
            mana("{4}{U}"),
            "Encore {4}{U} ({4}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::KITESAIL_SKIRMISHER
};

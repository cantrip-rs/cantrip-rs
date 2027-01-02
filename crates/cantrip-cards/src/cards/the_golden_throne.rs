use cantrip_api::*;
use cantrip_mechanics::{mana, targets::filters};
use cantrip_oracle as oracle;

/// "If you would lose the game" (CR 614.1a, 104.3): whatever for. A concession is no such loss (CR 104.3a), and an opponent
/// winning the game is none either (CR 104.2b).
fn you_would_lose(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::GameLoss(l) if l.player == asker.controller)
}

fn dont_lose(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::GameLoss(l) = proposal {
        l.replaced = true;
    }
}

/// "... instead exile The Golden Throne and your life total becomes 1" (CR 614.6, 119.5): what else would make the player lose
/// - ten poison counters - does at the next check (CR 704.3).
fn exile_it_and_go_to_one(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    g.exile(asker.source);
    g.set_life_total(asker.controller, 1);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::GameLoss,
        you_would_lose,
        dont_lose,
        "exile The Golden Throne and your life total becomes 1 instead",
    )
    .then(exile_it_and_go_to_one)],
    abilities: &[mana_ability(
        TAP.and(Cost::sacrifice(1, filters::creature)),
        add_by(|g, asker, _| mana::add_in_any_combination(g, asker, ColorSet(0b11111), 3)).yields_any(3),
        "A Thousand Souls Die Every Day \u{2014} {T}, Sacrifice a creature: Add three mana in any combination of colors.",
    )],
    ..oracle::THE_GOLDEN_THRONE
};

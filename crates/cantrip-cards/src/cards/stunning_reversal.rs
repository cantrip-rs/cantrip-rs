use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "The next time you would lose the game this turn" (CR 614.1a), whatever for; a concession is no such loss (CR 104.3a), and an opponent
/// winning the game is none either (CR 104.2b).
fn you_would_lose(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::GameLoss(l) if l.player == asker.controller)
}

fn dont_lose(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::GameLoss(l) = proposal {
        l.replaced = true;
    }
}

/// "... instead draw seven cards and your life total becomes 1" (CR 614.6, 119.5): what else would make the player lose - a library too
/// small for the draws, ten poison counters - does at the next check (CR 704.3).
fn draw_seven_at_one_life(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    g.draw(asker.controller, 7);
    g.set_life_total(asker.controller, 1);
    Vec::new()
}

/// "Exile Stunning Reversal." (CR 608.2c): the effect stays without it.
fn reverse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    replacements::make_replacement_this_turn(g, item)?;
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reverse),
    granted_replacements: &[granted_replacement(ReplacementKind::GameLoss, you_would_lose, dont_lose, "draw seven cards and your life total becomes 1 instead")
        .once()
        .text("The next time you would lose the game this turn, instead draw seven cards and your life total becomes 1.")
        .then(draw_seven_at_one_life)],
    ..oracle::STUNNING_REVERSAL
};

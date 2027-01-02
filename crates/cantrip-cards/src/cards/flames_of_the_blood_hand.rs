use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const NO_LIFE: &str = "If that player or that planeswalker's controller would gain life this turn, that player gains no life instead.";

/// "The damage can't be prevented" (CR 615.12), and the player it names is the one targeted, or the controller of the planeswalker as
/// it is dealt the damage: neither a redirection nor what becomes of the planeswalker changes who it is (the ruling, CR 608.2h).
fn four_unpreventable_and_no_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    let Some(player) = target.player().or_else(|| target.object().map(|id| g.controller(id))) else { return Ok(()) };
    g.damage_together_unpreventable(&[(item.object, target, 4)]);
    g.end_sentence();
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: Some(player) };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

fn that_player_would_gain_life(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.amount > 0 && q.replacement_player() == Some(l.player))
}

/// "... gains no life instead" (CR 614.1a, 119.10): the gain is replaced, so nothing that watches for a gain sees one.
fn no_life(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = 0;
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], four_unpreventable_and_no_life),
    granted_replacements: &[granted_replacement(ReplacementKind::LifeChange, that_player_would_gain_life, no_life, "gains no life instead").text(NO_LIFE)],
    ..oracle::FLAMES_OF_THE_BLOOD_HAND
};

use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The next time you would draw a card this turn": a draw of the player who activated the ability (CR 121.6).
fn you_would_draw(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    you_would_draw_a_card(q, asker, proposal)
}

fn instead(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    instead_of_drawing(q, asker, proposal);
}

/// "This enchantment deals 2 damage to any target instead" (CR 120.3, 608.2h): to the target of the activation that made the effect
/// - the player it names, or else the permanent it is about - if damage can still be dealt to that. The enchantment deals it as it
/// last existed where it has left. The draw is replaced whether or not damage is dealt.
fn deal_2_to_the_target(g: &mut dyn Game, asker: &Asker, about: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let target = g.replacement_player().map_or(Target::Object(about), Target::Player);
    if (targets::ANY.filter)(g, asker, target) {
        g.damage(asker.source, target, 2);
    }
    Vec::new()
}

/// "{1}: The next time you would draw a card this turn, ... instead": a replacement effect lasting the turn and used up by the one
/// draw it replaces (CR 614.1a, 611.2). "Any target" is chosen as the ability is activated (CR 602.2b, 601.2c), so the effect is made
/// about that target; with it illegal as the ability resolves none is made (CR 608.2b). Each activation makes one; with several, the
/// player chooses which applies to a draw (its ruling, CR 616.1).
fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = |player| EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player };
    match g.state().target(item, 0) {
        Target::Player(player) => g.add_player_effect(item.controller, item.object, rule(Some(player)), Duration::EndOfTurn),
        Target::Object(permanent) => g.add_effect(item.object, permanent, rule(None), Duration::EndOfTurn),
        Target::None | Target::Ability(_) => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        shield,
        "{1}: The next time you would draw a card this turn, this enchantment deals 2 damage to any target instead.",
    )
    .targets(&[targets::ANY])],
    granted_replacements: &[granted_replacement(ReplacementKind::Draw, you_would_draw, instead, "instead, this enchantment deals 2 damage to its target")
        .then(deal_2_to_the_target)
        .once()
        .text("The next time you would draw a card this turn, this enchantment deals 2 damage to any target instead.")],
    ..oracle::WORDS_OF_WAR
};

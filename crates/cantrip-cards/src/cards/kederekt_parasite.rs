use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::AN_OPPONENT_DRAWS_A_CARD;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have Kederekt Parasite deal 1 damage to that player?", "An opponent drew a card", "Deal damage", "Don't");

/// "If you control a red permanent": the intervening "if" (CR 603.4), asked as the ability triggers and again as it
/// resolves. "Red" is a word of this object's rules text, read through its words (CR 612).
fn you_control_a_red_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let red = q.words(asker.source).color(Color::Red);
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).colors.has(red))
}

/// "You may have this creature deal 1 damage to that player" (CR 603.5, 120.3): the opponent who drew, the trigger's
/// subject.
fn may_deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::damage_that_player(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            AN_OPPONENT_DRAWS_A_CARD,
            may_deal_damage,
            "Whenever an opponent draws a card, if you control a red permanent, you may have this creature deal 1 damage to that player.",
        )
        .condition(you_control_a_red_permanent),
    ],
    ..oracle::KEDEREKT_PARASITE
};

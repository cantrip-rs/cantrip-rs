use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you and/or at least one permanent you control becomes the target of a spell or ability an opponent controls"
/// (CR 115.1, 603.2c): `triggers::you_or_your_permanent_targeted_by_an_opponent`, about that player.
fn you_or_your_permanents_targeted_by_an_opponent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::you_or_your_permanent_targeted_by_an_opponent(q, source, event)?;
    let Event::BecameTarget { controller, .. } = *event else { return None };
    Fired::about(Target::Player(controller))
}

/// "... this enchantment deals 2 damage to that player." (CR 120.3)
fn two_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

/// "If this card is in your opening hand, you may begin the game with it on the battlefield" (CR 103.6) and the trigger, once for a
/// spell or ability however many of your things become its targets together (CR 603.2c, the ruling).
pub static CARD: CardDef = CardDef {
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, you_or_your_permanents_targeted_by_an_opponent),
        two_damage_to_that_player,
        "Whenever you and/or at least one permanent you control becomes the target of a spell or ability an opponent controls, this enchantment deals 2 damage to that player.",
    )
    .once_per_batch()],
    ..oracle::LEYLINE_OF_COMBUSTION
};

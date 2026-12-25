use cantrip_api::*;
use cantrip_mechanics::{effects, redirection, triggers};
use cantrip_oracle as oracle;

/// "Only this creature's owner may activate this ability." (CR 602.2): its owner, whoever controls it - and not its
/// controller, where that is another player.
fn owner_may_activate(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.obj(asker.source).owner == player
}

/// "The next 1 damage ... is dealt to its owner instead" (CR 614.9): its owner, whoever controls it as the ability resolves.
fn redirect_next_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    redirection::next_damage_this_turn(g, item, 0, item.object, Target::Object(item.object), Target::Player(owner), 1);
    Ok(())
}

/// "When this creature dies, its owner loses half their life, rounded up." (CR 700.4, 119.3, 107.1a): its owner, not its
/// last controller (the ruling); a life total of zero or less loses none (the ruling).
fn owner_loses_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    effects::lose_half_their_life(g, owner);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost::mana(ManaCost::ZERO),
            redirect_next_one,
            "{0}: The next 1 damage that would be dealt to this creature this turn is dealt to its owner instead. Only this creature's owner may activate this ability.",
        )
        .activated_by(owner_may_activate),
        triggered(triggers::THIS_DIES, owner_loses_half, "When this creature dies, its owner loses half their life, rounded up."),
    ],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to this creature this turn is dealt to its owner instead.")],
    ..oracle::PERSONAL_INCARNATION
};

use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability" (CR 603.2): the subject is the spell, whose
/// controller is asked as this ability resolves, or for an ability the player who controls it, which nothing changes.
fn this_becomes_the_target(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), by, controller, ability, .. } if *id == source => {
            Fired::about(if *ability { Target::Player(*controller) } else { Target::Object(*by) })
        }
        _ => None,
    }
}

/// "That spell or ability's controller sacrifices a land of their choice" (CR 608.2h, 701.21a): the player who controls the spell as
/// this resolves, or who last controlled it if it has left the stack, whoever cast it.
fn its_controller_sacrifices_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = match item.subject {
        Target::Player(player) => player,
        Target::Object(spell) => g.controller(spell),
        _ => return Ok(()),
    };
    cantrip_mechanics::sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, this_becomes_the_target),
        its_controller_sacrifices_a_land,
        "Whenever this creature becomes the target of a spell or ability, that spell or ability's controller sacrifices a land of their choice.",
    )],
    ..oracle::LAVA_RUNNER
};

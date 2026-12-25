use cantrip_api::*;
use cantrip_mechanics::fight::may_have_this_fight;
use cantrip_mechanics::statics::grant_delayed_ability;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_LEAVES};
use cantrip_oracle as oracle;

/// "Other creatures" (CR 613.1f): every creature on the battlefield but this one, whoever controls it.
fn other_creatures(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Creature)
}

/// "You may have it fight Grothama, All-Devouring" (CR 701.14, 201.5a): "you" is the attacking creature's controller, who chooses as
/// the ability resolves, and Grothama is the one that gave the creature this ability (`Acquired::source`). A Grothama that has
/// left the battlefield, or is no creature, fights nothing (CR 701.14b).
fn may_have_it_fight_grothama(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grothama = item.instance.acquired.source;
    if grothama != ObjectId::NONE {
        may_have_this_fight(g, item, grothama)?;
    }
    Ok(())
}

/// "Each player draws cards equal to the amount of damage dealt to Grothama this turn by sources they controlled" (CR 120.1, 121.2c):
/// controlled as they dealt it, combat damage and any other, whether or not the creature fought. Counted before anyone draws.
fn each_player_draws_for_damage_dealt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dealt_by = |player: PlayerId| -> u32 {
        g.history().damage_dealt().filter(|d| d.target == Target::Object(item.object) && d.controller == player).map(|d| d.amount).sum()
    };
    let draws: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, dealt_by(player))).collect();
    for (player, cards) in draws {
        g.draw(player, cards);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_ATTACKS, may_have_it_fight_grothama, "Whenever this creature attacks, you may have it fight Grothama, All-Devouring.")],
    statics: &[static_ability(
        Layer::Ability,
        other_creatures,
        grant_delayed_ability,
        "Other creatures have \"Whenever this creature attacks, you may have it fight Grothama, All-Devouring.\"",
    )],
    abilities: &[triggered(
        THIS_LEAVES,
        each_player_draws_for_damage_dealt,
        "When Grothama leaves the battlefield, each player draws cards equal to the amount of damage dealt to Grothama this turn by sources they controlled.",
    )],
    ..oracle::GROTHAMA_ALL_DEVOURING
};

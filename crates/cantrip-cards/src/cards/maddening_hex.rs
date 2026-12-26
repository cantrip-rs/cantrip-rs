use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted player casts a noncreature spell" (CR 601.2i, 303.4): that player the ability's subject.
fn enchanted_player_casts_a_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let enchanted = q.obj(me.source).attached_player?;
    triggers::player_casts_noncreature_spell(q, me.source, event).filter(|fired| fired.subject == Target::Player(enchanted))
}

/// "Roll a d6. This Aura deals damage to that player equal to the result. Then attach this Aura to another one of your opponents
/// chosen at random." (CR 706.2, 120.3, 701.3): "another" is one other than that player; with no such opponent it stays where it is.
fn hex(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let result = g.roll_die(item.controller, 6).result.max(0) as u32;
    g.damage(item.object, Target::Player(player), result);
    let others: Vec<PlayerId> = g.state().opponents(item.controller).filter(|&opponent| opponent != player).collect();
    if let Some(next) = library::random_of(g, &others) {
        g.attach_to_player(item.object, next);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, enchanted_player_casts_a_noncreature_spell),
        hex,
        "Whenever enchanted player casts a noncreature spell, roll a d6. This Aura deals damage to that player equal to the result. Then attach this Aura to another one of your opponents chosen at random.",
    )],
    ..oracle::MADDENING_HEX
};

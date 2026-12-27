use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, triggers};
use cantrip_oracle as oracle;

const LEND: Question = Question::new(
    "GainControl",
    "have that player gain control of equipped creature until end of turn?",
    "If you do, untap it",
    "Give control",
    "Keep control",
);

/// "You may have that player gain control of equipped creature until end of turn. If you do, untap it." (CR 608.2c-d, 611.2a): the
/// creature this Equipment is attached to as the ability resolves, or was as it left the battlefield (CR 608.2h).
fn lend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let Some(creature) = g.obj(item.object).attached_to else { return Ok(()) };
    if g.is_on_battlefield(creature)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&LEND))?
        && g.gain_control(item.object, creature, player, Duration::EndOfTurn)
    {
        g.end_sentence();
        g.untap(creature);
    }
    Ok(())
}

/// "Equipped creature ... can't attack you or planeswalkers you control" (CR 508.1c): "you" is this Equipment's controller,
/// whoever controls the creature. A rule of the Equipment's, not an ability the creature has.
fn equipped_creature_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !attach::attached_to_it(q, asker, attacker) || !statics::attacks_you_or_your_planeswalker(q, asker, at)
}

const EQUIPPED: &str = "Equipped creature gets +2/+2, has haste, can't attack you or planeswalkers you control, and can't be sacrificed.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_haste, EQUIPPED),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, EQUIPPED).continues(),
    ],
    attack_rules: &[equipped_creature_cant_attack_you],
    // "... and can't be sacrificed" (CR 701.21a), as an effect's instruction or as a cost.
    sacrifice_bans: &[attach::attached_to_it],
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            lend,
            "At the beginning of each opponent's upkeep, you may have that player gain control of equipped creature until end of turn. If you do, untap it.",
        ),
        attach::equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::ASSAULT_SUIT
};

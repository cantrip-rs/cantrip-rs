use cantrip_api::*;
use cantrip_mechanics::{choose, crew::crew, sacrifice_chosen, select, triggers, villainous};
use cantrip_oracle as oracle;

const SACRIFICE: u8 = 0;
const BE_TAKEN_FROM: u8 = 1;

/// "Defending player faces a villainous choice - That player sacrifices a creature of their choice, or you gain control of a creature
/// of your choice that player controls until end of turn. If you gain control of a creature this way, tap it, and it's attacking that
/// player." (CR 701.55a, 508.5, 613.1b): the last sentence belongs to the second option alone. The creature is chosen as that option
/// is carried out, with no target; it is put into the combat, not declared, so nothing that triggers on attacking sees it and no
/// restriction or cost to attack holds it back (CR 508.4, 508.4c).
fn defending_player_faces_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let options = [Label::Card(item.ability.card, SACRIFICE), Label::Card(item.ability.card, BE_TAKEN_FROM)];
    villainous::each_faces_a_choice(g, item, &[defending], options, |g, player, chosen| {
        if chosen == SACRIFICE {
            return sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature)).map(drop);
        }
        let theirs = choose::creatures_of(g, player);
        let one = select::creature_cards(select::as_many_as_can(1));
        for creature in choose::select(g, item.controller, item.object, Purpose::Choose, theirs, one)? {
            if g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn) {
                g.end_sentence();
                instruction(g, |g| {
                    g.tap(creature);
                    g.enter_combat_attacking(creature, Target::Player(player));
                });
            }
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    labels: &["Sacrifice a creature of your choice", "That player gains control of a creature you control, and it attacks you"],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            defending_player_faces_the_choice,
            "Midnight Entity \u{2014} Whenever this Vehicle attacks, defending player faces a villainous choice \u{2014} That player sacrifices a creature of their choice, or you gain control of a creature of your choice that player controls until end of turn. If you gain control of a creature this way, tap it, and it's attacking that player.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MIDNIGHT_CRUSADER_SHUTTLE
};

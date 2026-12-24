use cantrip_api::*;
use cantrip_mechanics::triggers::{creature_you_control_with_flying_attacks, ward, THIS_ENTERS};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "BecomeRedDragon",
    "have the attacking creature become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of turn?",
    "Chosen as Shadow Puppeteers' attack trigger resolves",
    "Become a Dragon",
    "Don't",
);

/// "You may have it become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of
/// turn" (CR 611.2c): the attacking creature, the subject, asked only while it is still on the battlefield (CR 400.7). It becomes a
/// Dragon in layer 4 and red in layer 5 as well as what it was (CR 205.1b, 105.3), both words of the text (CR 612.2), and has
/// base 4/4 in layer 7b, under its counters and pumps. It keeps its abilities, flying included.
fn it_becomes_a_red_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    if !g.is_on_battlefield(attacker) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let words = g.words(item.object);
    let dragon = words.subtype(Subtype::Dragon);
    let red = words.colors(ColorSet::of(Color::Red));
    instruction(g, |g| {
        g.add_effect(item.object, attacker, EffectKind::AddSubtype(dragon), Duration::EndOfTurn);
        g.add_effect(item.object, attacker, EffectKind::AddColors(red), Duration::EndOfTurn);
        g.add_effect(item.object, attacker, EffectKind::SetPt(4, 4), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(THIS_ENTERS, tokens::create_faerie_rogues::<2>, "When this creature enters, create two 1/1 black Faerie Rogue creature tokens with flying."),
        triggered(
            when(EventMask::ATTACKS, creature_you_control_with_flying_attacks),
            it_becomes_a_red_dragon,
            "Whenever a creature you control with flying attacks, you may have it become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of turn.",
        ),
    ],
    ..oracle::SHADOW_PUPPETEERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_ROGUE];

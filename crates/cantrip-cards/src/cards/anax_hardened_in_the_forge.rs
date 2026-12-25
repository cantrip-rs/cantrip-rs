use cantrip_api::*;
use cantrip_mechanics::{devotion, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Anax's power is equal to your devotion to red" (CR 604.3, 700.5, layer 7a): a characteristic-defining ability counting the {R}
/// in the mana costs of permanents its controller controls, the color word read through the words of Anax's text (CR 612).
fn power_is_devotion_to_red(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let red = ColorSet::of(q.words(source).color(Color::Red));
    chars.power = Some(devotion::devotion_in_layers(q, q.controller(source), red) as i32);
}

/// "create a 1/1 red Satyr creature token with 'This token can't block.' If the creature had power 4 or greater, create two of those
/// tokens instead." The power is the dying creature's as it last was on the battlefield (CR 603.10a, 608.2h): the trigger's subject.
fn satyrs_for_the_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = match item.subject {
        Target::Object(died) if targets::power_or_last_known(g, died) >= 4 => 2,
        _ => 1,
    };
    tokens::create(g, item.controller, &tokens::SATYR, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, power_is_devotion_to_red, "Anax's power is equal to your devotion to red.").lost_pt(0, 3)],
    abilities: &[triggered(
        triggers::THIS_OR_ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        satyrs_for_the_creature,
        "Whenever Anax or another nontoken creature you control dies, create a 1/1 red Satyr creature token with \"This token can't block.\" If the creature had power 4 or greater, create two of those tokens instead.",
    )],
    ..oracle::ANAX_HARDENED_IN_THE_FORGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SATYR];

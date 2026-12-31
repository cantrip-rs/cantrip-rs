use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature's power and toughness are each equal to the number of experience counters you have." (CR 208.2a, 604.3, 122.1): a
/// characteristic-defining ability in layer 7a, counting the experience counters of the token's controller (CR 109.5) as the layers
/// apply.
fn power_and_toughness_are_your_experience_counters(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().player(q.controller(source)).experience() as i32;
    chars.power = Some(n);
    chars.toughness = Some(n);
}

const SPIRIT_TEXT: &str = "This creature's power and toughness are each equal to the number of experience counters you have.";

/// The white and black Spirit enchantment creature token (CR 111.4) that Daxos makes, with its power and toughness each equal to the
/// experience counters its controller has. Daxos the Returned alone makes it.
pub static SPIRIT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White).with(Color::Black)),
    types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]),
    statics: &[characteristic_defining(Layer::PtDefine, power_and_toughness_are_your_experience_counters, SPIRIT_TEXT).lost_pt(0, 0)],
    text: SPIRIT_TEXT,
    ..token!(Spirit)
};

/// "Create a white and black Spirit enchantment creature token" (CR 111.1): made under the ability's controller as it resolves.
fn create_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ENCHANTMENT_SPELL_YOU_CAST,
            effects::get_an_experience_counter,
            "Whenever you cast an enchantment spell, you get an experience counter.",
        ),
        ability(
            cost("{1}{W}{B}"),
            create_spirit,
            "{1}{W}{B}: Create a white and black Spirit enchantment creature token. It has \"This creature's power and toughness are each equal to the number of experience counters you have.\"",
        ),
    ],
    ..oracle::DAXOS_THE_RETURNED
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT];

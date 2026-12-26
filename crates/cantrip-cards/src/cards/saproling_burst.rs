use cantrip_api::*;
use cantrip_mechanics::statics::power_and_toughness_are_the_counters_on_the_one_that_made_it;
use cantrip_mechanics::{fading, triggers};
use cantrip_oracle as oracle;

/// The Saproling creature token (CR 111.4), its color and its power and toughness set by the Saproling Burst that makes it.
pub static SAPROLING_TOKEN: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_counters_on_the_one_that_made_it::<{ CounterKind::Fade as usize }>,
        "This token's power and toughness are each equal to the number of fade counters on Saproling Burst.",
    )
    .lost_pt(0, 0)],
    text: "This token's power and toughness are each equal to the number of fade counters on Saproling Burst.",
    ..token!(Saproling)
};

/// "Create a green Saproling creature token. It has "This token's power and toughness are each equal to the number of fade counters on
/// Saproling Burst."" (CR 111.1, 111.4): the token is made with the words of this enchantment's text, one under its controller (CR 111.2).
/// The cost, "Remove a fade counter from this enchantment," is paid on activation (CR 602.2, 118.3).
fn create_a_saproling_made_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&SAPROLING_TOKEN);
    // The color is read through the enchantment's words, so a text-changing effect on it makes a token of that color (CR 612.2).
    let color = g.words(item.object).color(Color::Green);
    let values = g
        .token_copy(card, item.object)
        .unwrap_or(Copiable::of(card))
        .naming_source(item.object)
        .colored(ColorSet::of(color));
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// Where the ability that creates the tokens is in `abilities`: what "created with this enchantment" is linked to (CR 607.2c).
const CREATES: u8 = 1;

/// "Destroy all tokens created with this enchantment. They can't be regenerated." (CR 607.2c, 701.8a, 701.19c): those its own ability
/// made, whoever controls them. A token another effect made as a copy of one (populate) is not one of them, and one that a creature card
/// has mutated over is no token any more (CR 731.2d).
fn destroy_the_tokens_created_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creator = AbilityRef { card: g.card_id(&CARD), index: CREATES };
    let created = g.history().tokens_created_by(g.linked(item), creator);
    let tokens: Vec<ObjectId> = created.filter(|&id| g.is_on_battlefield(id) && g.obj(id).token).collect();
    g.destroy_all_no_regen(&tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<7>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Saproling Burst. If you can't, sacrifice it."),
        ability(
            remove_counters(CounterKind::Fade, 1),
            create_a_saproling_made_with_this,
            "Remove a fade counter from this enchantment: Create a green Saproling creature token. It has \"This token's power and toughness are each equal to the number of fade counters on Saproling Burst.\"",
        ),
        triggered(
            triggers::THIS_LEAVES,
            destroy_the_tokens_created_with_this,
            "When this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated.",
        ),
    ],
    ..oracle::SAPROLING_BURST
};

pub static EXTRA: &[&CardDef] = &[&SAPROLING_TOKEN];

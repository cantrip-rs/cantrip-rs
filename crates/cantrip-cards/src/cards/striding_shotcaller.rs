use cantrip_api::*;
use cantrip_mechanics::{effects, prepare, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to X target creatures. Those creatures gain flying until end of turn. Draw a card."
/// (CR 601.2c, 608.2b-c, 611.2c): those still legal get the counter together and then flying. With every target chosen
/// illegal the spell doesn't resolve; with none chosen it does, and the card is drawn.
fn run_the_play_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    g.end_sentence();
    effects::targets_gain(g, item, Keyword::Flying)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

/// Striding Shotcaller's prepare spell (CR 723): not a card, only ever a copy, cast from exile (CR 723.3c).
pub static RUN_THE_PLAY: CardDef = CardDef {
    name: "Run the Play",
    cost: mana("{X}{G}{U}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], run_the_play_effect),
    text: "Put a +1/+1 counter on each of up to X target creatures. Those creatures gain flying until end of turn. Draw a card.",
    ..CardDef::BLANK
};

/// "Whenever one or more creatures you control deal combat damage to a player" (CR 510.2, 603.2c): one trigger for each
/// player damaged (`sums_per_subject`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        prepare::become_prepared,
        "Whenever one or more creatures you control deal combat damage to a player, this creature becomes prepared.",
    )
    .sums_per_subject()],
    prepare: Some(&RUN_THE_PLAY),
    ..oracle::STRIDING_SHOTCALLER
};

pub static EXTRA: &[&CardDef] = &[&RUN_THE_PLAY];

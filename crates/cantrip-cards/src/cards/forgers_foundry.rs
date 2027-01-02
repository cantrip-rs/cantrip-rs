use cantrip_api::*;
use cantrip_mechanics::{choose, replacements};
use cantrip_oracle as oracle;

static EXILE_IT: Question = Question::new(
    "Exile",
    "exile that spell instead of putting it into its owner's graveyard?",
    "You may cast it later with Forger's Foundry's last ability",
    "Exile it",
    "Don't exile it",
);

/// "When you spend this mana to cast an instant or sorcery spell with mana value 3 or less" (CR 603.7a, 202.3e): the ability rides the
/// mana (`Adds::when_spent`), so it triggers though the Foundry has left by then. The spell's mana value counts the X chosen for it.
fn spent_on_an_instant_or_sorcery_of_mana_value_3_or_less(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } => {
            let chars = q.chars(spell);
            let fits = (chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) && q.mana_value(spell) <= 3;
            fits.then_some(Target::Object(spell)).and_then(Fired::about)
        }
        _ => None,
    }
}

/// "You may cast any number of spells from among cards exiled with this artifact without paying their mana costs" (CR 607.2b, 608.2g):
/// one at a time, as this ability resolves.
fn cast_any_number_exiled_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    choose::cast_any_number_free(g, item.controller, item.object, &cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add(Mana::U).when_spent(0),
            "{T}: Add {U}. When you spend this mana to cast an instant or sorcery spell with mana value 3 or less, you may exile that spell instead of putting it into its owner's graveyard as it resolves.",
        ),
        ability(
            cost("{3}{U}{U}, {T}"),
            cast_any_number_exiled_with_this,
            "{3}{U}{U}, {T}: You may cast any number of spells from among cards exiled with this artifact without paying their mana costs. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, spent_on_an_instant_or_sorcery_of_mana_value_3_or_less),
        replacements::exile_it_with_this_as_it_resolves,
        "When you spend this mana to cast an instant or sorcery spell with mana value 3 or less, you may exile that spell instead of putting it into its owner's graveyard as it resolves.",
    )],
    // "You may": asked as the spell would be put into the graveyard (CR 614.1a), not as the trigger resolves.
    granted_replacements: &[replacements::EXILED_WITH_THIS_AS_IT_RESOLVES
        .optional(&EXILE_IT)
        .text("you may exile that spell instead of putting it into its owner's graveyard as it resolves.")],
    ..oracle::FORGERS_FOUNDRY
};

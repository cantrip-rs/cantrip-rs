use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, search_zone_and_or_library_to_hand};
use cantrip_mechanics::partner_with;
use cantrip_mechanics::prevention::{self, choose_source};
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const AJANI: &str = "Ajani, Valiant Protector";

const MAY_SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library and/or graveyard for Ajani, Valiant Protector?",
    "Reveal it and put it into your hand",
    "Search",
    "Don't search",
);

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for Ajani, Valiant Protector?",
    "Reveal it and put it into your hand, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "A card named Ajani, Valiant Protector" (CR 201.2, 701.23): judged by the names of each card, wherever it is.
fn named_ajani(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    partner_with::named(q, choice, AJANI)
}
const NAMED_AJANI: Part = part(&(named_ajani as SelectFn), 0, "named Ajani, Valiant Protector");

/// "When this enchantment enters, you may search your library and/or graveyard for a card named Ajani, Valiant Protector, reveal
/// it, and put it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the "may" is asked
/// first, then `library::search_zone_and_or_library_to_hand` with the graveyard (the library is searched and shuffled only if
/// its owner chooses to, a graveyard-only search shuffles nothing).
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !ask_may_search(g, you, item.object, &MAY_SEARCH)? {
        return Ok(());
    }
    let rule: Selection = select::cards(select::up_to(1)).with(NAMED_AJANI);
    search_zone_and_or_library_to_hand(g, you, item.object, &[Zone::graveyard(you)], &ASK, rule)
}

/// "A creature of your choice" as the ability resolves (CR 609.7a): any creature permanent, not targeted.
fn creature_of_your_choice() -> Selection {
    select::creature_permanents(select::exactly(1)).called("creature")
}

/// "Sacrifice this enchantment: Prevent all combat damage a creature of your choice would deal this turn" (CR 615.1, 609.7a): the
/// creature chosen as the ability resolves, the prevention about it until end of turn (CR 615.4). Nothing if none is chosen.
fn prevent_chosen_creatures_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = choose_source(g, item, creature_of_your_choice())? else { return Ok(()) };
    g.add_effect(
        item.object,
        creature,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            enters,
            "When this enchantment enters, you may search your library and/or graveyard for a card named Ajani, Valiant Protector, reveal it, and put it into your hand. If you search your library this way, shuffle.",
        ),
        ability(
            SACRIFICE_THIS,
            prevent_chosen_creatures_combat_damage,
            "Sacrifice this enchantment: Prevent all combat damage a creature of your choice would deal this turn.",
        ),
    ],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage a creature of your choice would deal this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::AJANIS_AID
};

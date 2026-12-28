use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::named_card_search;
use cantrip_mechanics::prevention::{self, choose_source};
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this enchantment enters, you may search your library and/or graveyard for a card named Ajani, Valiant Protector, reveal
/// it, and put it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the shared
/// `library::may_search_library_and_or_graveyard_named_to_hand` with the name's questions and rule.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (may, ask, rule) = named_card_search!("Ajani, Valiant Protector");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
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

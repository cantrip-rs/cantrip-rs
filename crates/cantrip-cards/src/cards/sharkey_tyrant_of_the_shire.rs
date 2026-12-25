use cantrip_api::*;
use cantrip_mechanics::statics::{grant_nonmana_activated_abilities_of_permanents, itself};
use cantrip_oracle as oracle;

/// "Activated abilities of lands your opponents control can't be activated unless they're mana abilities" (CR 602.5, 605.1a). Judged on
/// the source as it is now, a land permanent on the battlefield a player other than this permanent's controller controls (CR 109.2,
/// 109.5), whoever would activate it. The abilities Sharkey has from the next sentence are its own, no land's, so they are not barred.
fn only_mana_abilities_of_opposing_lands(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, ability: &ActivatedDef) -> bool {
    ability.is_mana_ability() || !(q.is_on_battlefield(source) && q.chars(source).is(CardType::Land) && q.controller(source) != asker.controller)
}

/// "Sharkey has all activated abilities of lands your opponents control except mana abilities." A static ability of itself (CR 604.1,
/// 613.1f, layer 6): each ability is Sharkey's own as written, so "this land" in it means Sharkey (the rulings).
fn nonmana_abilities_of_opposing_lands(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let s = view.state();
    let controller = s.obj(source).controller;
    grant_nonmana_activated_abilities_of_permanents(view, chars, |id| s.obj(id).controller != controller, |donor| donor.is(CardType::Land));
}

/// "Mana of any type can be spent to activate Sharkey's abilities" (CR 609.4b): every ability of Sharkey, however it has it, for
/// whoever activates it; colorless mana in a cost ({C}) can be paid with colored mana too.
fn sharkeys_abilities(_: &dyn Query, asker: &Asker, spending: &SpendingAsked) -> AnyMana {
    match spending.purpose {
        SpendingFor::Activating(..) if spending.source == Some(asker.source) => AnyMana::Type,
        _ => AnyMana::No,
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself,
        nonmana_abilities_of_opposing_lands,
        "Sharkey has all activated abilities of lands your opponents control except mana abilities.",
    )],
    activation_rules: &[only_mana_abilities_of_opposing_lands],
    spend_any_mana: &[sharkeys_abilities],
    ..oracle::SHARKEY_TYRANT_OF_THE_SHIRE
};

use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| create_a_token_then_attach_this(g, item, &tokens::CITIZEN),
            "When this Equipment enters, create a 1/1 green and white Citizen creature token, then attach this Equipment to it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    // "Sacrifice Citizen's Crowbar" in the ability the Crowbar gives (CR 118.3, 201.5a): the Crowbar that gave this instance.
    delayed: &[ability(cost("{W}, {T}").and(SACRIFICE_GIVER), effects::destroy_first_target, "{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target artifact or enchantment.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature gets +1/+1 and has \"{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target artifact or enchantment.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has \"{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target artifact or enchantment.\"").continues(),
    ],
    ..oracle::CITIZENS_CROWBAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];

use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// Adanto, the First Fort: "{T}: Add {W}." and "{2}{W}, {T}: Create a 1/1 white Vampire creature token with lifelink." (CR 712.2).
pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(cost("{2}{W}, {T}"), tokens::create_a_vampire_lifelink, "{2}{W}, {T}: Create a 1/1 white Vampire creature token with lifelink."),
    ],
    ..oracle::ADANTO_THE_FIRST_FORT
};

/// "When Legion's Landing enters, create a 1/1 white Vampire creature token with lifelink." and "When you attack with three or
/// more creatures, transform Legion's Landing." (CR 508.1, 603.2, 701.27a): the creatures declared as attackers together, the
/// Landing no creature itself.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_vampire_lifelink, "When Legion's Landing enters, create a 1/1 white Vampire creature token with lifelink."),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<3>),
            effects::transform_self,
            "When you attack with three or more creatures, transform Legion's Landing.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::LEGIONS_LANDING
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];

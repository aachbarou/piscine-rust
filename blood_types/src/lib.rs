use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Debug)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

const ALL_BLOOD_TYPES: [BloodType; 8] = [
    BloodType { antigen: Antigen::A, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::A, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::B, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::B, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::O, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::O, rh_factor: RhFactor::Negative },
];

impl fmt::Display for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rh_symbol = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{:?}{}", self.antigen, rh_symbol)
    }
}

impl FromStr for Antigen {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A" => Ok(Antigen::A),
            "AB" => Ok(Antigen::AB),
            "B" => Ok(Antigen::B),
            "O" => Ok(Antigen::O),
            _ => Err(()),
        }
    }
}

impl FromStr for RhFactor {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(RhFactor::Positive),
            "-" => Ok(RhFactor::Negative),
            _ => Err(()),
        }
    }
}

impl FromStr for BloodType {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 2 {
            return Err(());
        }
        let (antigen_str, rh_str) = s.split_at(s.len() - 1);
        Ok(BloodType {
            antigen: antigen_str.parse()?,
            rh_factor: rh_str.parse()?,
        })
    }
}

impl BloodType {
    pub fn can_receive_from(&self, donor: &Self) -> bool {
        let antigen_match = match (self.antigen, donor.antigen) {
            (_, Antigen::O) => true,
            (Antigen::AB, _) => true,
            (Antigen::A, Antigen::A) => true,
            (Antigen::B, Antigen::B) => true,
            _ => false,
        };

        let rh_match = match (self.rh_factor, donor.rh_factor) {
            (_, RhFactor::Negative) => true,
            (RhFactor::Positive, RhFactor::Positive) => true,
            _ => false,
        };

        antigen_match && rh_match
    }

    pub fn donors(&self) -> Vec<Self> {
        ALL_BLOOD_TYPES
            .iter()
            .filter(|&donor| self.can_receive_from(donor))
            .copied()
            .collect()
    }

    pub fn recipients(&self) -> Vec<Self> {
        ALL_BLOOD_TYPES
            .iter()
            .filter(|&recipient| recipient.can_receive_from(self))
            .copied()
            .collect()
    }
}
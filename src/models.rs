#[allow(dead_code)]
#[allow(unused_imports, unused_associated_type_bounds)]
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fmt::{Display, Write},
    result,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    NavigateToEpicDetail { epic_id: u32 },
    NavigateToStoryDetail { epic_id: u32, story_id: u32 },
    NavigateToPreviousPage,
    CreateEpic,
    UpdateEpicStatus { epic_id: u32 },
    DeleteEpic { epic_id: u32 },
    CreateStory { epic_id: u32 },
    UpdateStoryStatus { story_id: u32 },
    DeleteStory { epic_id: u32, story_id: u32 },
    Exit,
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq, Debug, Clone)]
pub enum Status {
    Open,
    InProgress,
    Resolved,
    Closed,
}

impl Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Status::Open => f.write_str("OPEN"),
            Status::InProgress => f.write_str("INPROGRESS"),
            Status::Resolved => f.write_str("RESOLVED"),
            Status::Closed => f.write_str("CLOSED"),
        }
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct Story {
    pub name: String,
    pub description: String,
    pub status: Status,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct Epic {
    pub name: String,
    pub description: String,
    pub status: Status,
    pub stories: Vec<u32>,
}

pub struct Epic_as_str<'a> {
    epic: &'a Epic,
    index: usize,
}
pub struct Epic_general_str<'a> {
    epic: &'a Epic,
    index: usize,
}

impl<'a> ExactSizeIterator for Epic_as_str<'a> {
    fn len(&self) -> usize {
        3 - self.index
    }
}

impl<'a> ExactSizeIterator for Epic_general_str<'a> {
    fn len(&self) -> usize {
        2 - self.index
    }
}

// TODO - improve iterate over the structure via macro  #[proc_macro_derive(Iterable)]
impl<'a> Iterator for Epic_as_str<'a> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.index += 1;
        match self.index {
            0 => Some(self.epic.name.to_owned()),
            1 => Some(self.epic.description.to_owned()),
            2 => Some(self.epic.status.to_string()),
            // 3 => Some(format!("{:?}", self.epic.stories)),
            _ => None,
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = 3 - self.index;
        (len, Some(len))
    }
}

impl<'a> Iterator for Epic_general_str<'a> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        // self.index +=1;
        let result = match self.index {
            0 => Some(self.epic.name.to_owned()),
            1 => Some(self.epic.status.to_string()),
            _ => return None,
        };

        self.index += 1;
        result
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = 2 - self.index;
        (len, Some(len))
    }
}

impl Epic {
    pub fn iter(&self) -> Epic_as_str {
        Epic_as_str {
            epic: &self,
            index: 0,
        }
    }
    pub fn general_iter(&self) -> Epic_general_str {
        Epic_general_str {
            epic: &self,
            index: 0,
        }
    }
}

impl Epic {
    pub fn new(name: String, description: String) -> Self {
        Epic {
            name: name,
            description: description,
            status: Status::Open,
            stories: vec![],
        }
    }
}

impl Story {
    pub fn new(name: String, description: String) -> Self {
        Story {
            name: name,
            description: description,
            status: Status::Open,
        }
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct DBState {
    pub last_item_id: u32,
    pub epics: HashMap<u32, Epic>,
    pub stories: HashMap<u32, Story>,
}

#[cfg(test)]
mod tests {
    use crate::models::Epic;

    #[test]
    fn print_epic() {
        let mut epic = Epic::new("name".to_owned(), "description".to_owned());
        epic.stories.push(1);
        epic.stories.push(2);
        epic.stories.push(3);

        for f in epic.iter() {
            println!("{}", format!("{f}"));
        }
    }
}

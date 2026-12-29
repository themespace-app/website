CREATE TABLE `theme_favorites` (
	`owner_id` text NOT NULL,
	`theme` text NOT NULL,
	`added_at` text NOT NULL,
	PRIMARY KEY(`owner_id`, `theme`)
);

CREATE TABLE lecture_completions (
    user_id TEXT NOT NULL,
    lecture_id TEXT NOT NULL,
    course_id TEXT NOT NULL,
    completed_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, lecture_id),
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (lecture_id) REFERENCES lectures(id),
    FOREIGN KEY (course_id) REFERENCES courses(id)
);

-- Index for faster course progress calculation
CREATE INDEX idx_lecture_completions_user_course ON lecture_completions(user_id, course_id);
